#!/usr/bin/env python3
"""Rebuild the local Ashen recolor from the installed Catppuccin Mocha Dark theme."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import json
import os
import re
import shutil
import subprocess
import tempfile
import zipfile

SOURCE = Path('/usr/share/icons/catppuccin-mocha-dark-cursors')
DEST = Path(__file__).resolve().parent
COLORS = {
    '#1e1e2e': '#0e1116', '#cdd6f4': '#b4b4b4', '#232627': '#191919',
    '#b4befe': '#df6464', '#f38ba8': '#df6464', '#fab387': '#df6464',
    '#89b4fa': '#df6464', '#a6e3a1': '#df6464', '#eba0ac': '#df6464',
    '#cba6f7': '#df6464',
}
SIZES = (12, 17, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72)

def recolor(text):
    return re.sub(r'#[0-9a-fA-F]{6}\b', lambda m: COLORS.get(m[0].lower(), m[0]), text)

for name in ('AUTHORS', 'LICENSE'):
    shutil.copy2(SOURCE / name, DEST / name)
scalable = DEST / 'cursors_scalable'
shutil.copytree(SOURCE / 'cursors_scalable', scalable, symlinks=True, dirs_exist_ok=True)
for directory in scalable.iterdir():
    if directory.is_symlink():
        continue
    for svg in directory.glob('*.svg'):
        svg.write_text(recolor(svg.read_text()))

hypr = DEST / 'hyprcursors'
hypr.mkdir(exist_ok=True)
for archive in (SOURCE / 'hyprcursors').iterdir():
    target = hypr / archive.name
    if archive.is_symlink():
        if not target.exists() and not target.is_symlink():
            target.symlink_to(os.readlink(archive))
        continue
    with zipfile.ZipFile(archive) as src, zipfile.ZipFile(target, 'w', zipfile.ZIP_DEFLATED) as dst:
        for item in src.infolist():
            data = src.read(item.filename)
            if item.filename.endswith('.svg'):
                data = recolor(data.decode()).encode()
            dst.writestr(item, data)

cursors = DEST / 'cursors'
cursors.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='ashen-cursors-') as temporary:
    temp = Path(temporary)
    jobs = []
    configurations = {}
    for directory in scalable.iterdir():
        if directory.is_symlink():
            continue
        frames = json.loads((directory / 'metadata.json').read_text())
        lines = []
        for size in SIZES:
            for index, frame in enumerate(frames):
                scale = size / frame['nominal_size']
                png = temp / f'{directory.name}-{size}-{index}.png'
                jobs.append((directory / frame['filename'], scale, png))
                lines.append(f"{size} {round(frame['hotspot_x'] * scale)} {round(frame['hotspot_y'] * scale)} {png} {frame.get('delay', 0)}")
        configurations[directory.name] = '\n'.join(lines) + '\n'
    def render(job):
        svg, scale, png = job
        subprocess.run(['rsvg-convert', '--zoom', str(scale), '--output', str(png), str(svg)], check=True)
    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(render, jobs))
    for name, content in configurations.items():
        config = temp / f'{name}.conf'
        config.write_text(content)
        subprocess.run(['xcursorgen', str(config), str(cursors / name)], check=True)
for alias in (SOURCE / 'cursors').iterdir():
    if alias.is_symlink():
        target = cursors / alias.name
        if not target.exists() and not target.is_symlink():
            target.symlink_to(os.readlink(alias))

(DEST / 'index.theme').write_text('[Icon Theme]\nName=Catppuccin Ashen Dark\nComment=Catppuccin Mocha Dark recolored for the local Ashen desktop\nInherits=Adwaita\n')
(DEST / 'manifest.hl').write_text('name = Catppuccin Ashen Dark\ndescription = Catppuccin Mocha Dark in the Ashen palette\nversion = 1.0.0\ncursors_directory = hyprcursors\n')
(DEST / 'README.md').write_text('Catppuccin Mocha Dark, recolored for this desktop.\n\nBase: #0e1116; outline: #b4b4b4; accent: #df6464.\nSize used by the desktop: 17. Original animations and hotspots are retained.\n\nRebuild: python rebuild.py (requires the installed catppuccin-cursors-mocha, rsvg-convert and xcursorgen).\nUpstream credits and license are in AUTHORS and LICENSE.\n')
print(f'Built {len(configurations)} cursor shapes, {len(SIZES)} sizes, {len(jobs)} frames into {DEST}')

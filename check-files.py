#!/usr/bin/env python3
"""Check a copied dotfiles bundle without installing or changing the system."""
import argparse
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
MANIFEST = ROOT / 'files-manifest.json'


def inventory():
    result = {}
    for path in sorted(ROOT.rglob('*')):
        rel = path.relative_to(ROOT)
        if any(part in {'.git', 'target', '__pycache__', '.venv'} for part in rel.parts):
            continue
        if path == MANIFEST or path.name.endswith(('.log', '.tmp')):
            continue
        if path.is_symlink():
            result[str(rel)] = {'link': str(path.readlink())}
        elif path.is_file():
            result[str(rel)] = {'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write-manifest', action='store_true', help='Refresh inventory after intentional edits')
    args = parser.parse_args()
    actual = inventory()
    if args.write_manifest:
        MANIFEST.write_text(json.dumps(actual, ensure_ascii=False, indent=2) + '\n')
        print(f'Manifest saved: {len(actual)} files and links.')
        return 0
    if not MANIFEST.is_file():
        print('Missing files-manifest.json', file=sys.stderr)
        return 1
    expected = json.loads(MANIFEST.read_text())
    errors = []
    for name, metadata in expected.items():
        if name not in actual:
            errors.append(f'Missing: {name}')
        elif actual[name] != metadata:
            errors.append(f'Changed: {name}')
    for name, metadata in actual.items():
        if 'link' not in metadata:
            continue
        link = ROOT / name
        target = metadata['link']
        if Path(target).is_absolute():
            errors.append(f'Absolute symlink: {name} -> {target}')
            continue
        resolved = (link.parent / target).resolve()
        # The GTK4 links point to ~/.themes after installation. Map this
        # intentional deployment layout to the themes bundled in this folder.
        try:
            rel = resolved.relative_to(ROOT)
        except ValueError:
            errors.append(f'External symlink: {name} -> {target}')
            continue
        if rel.parts and rel.parts[0] == '.themes':
            resolved = ROOT / 'themes' / Path(*rel.parts[1:])
        if not resolved.exists():
            errors.append(f'Broken symlink: {name} -> {target}')
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        print('After intentional changes run: python3 check-files.py --write-manifest', file=sys.stderr)
        return 1
    added = len(actual.keys() - expected.keys())
    print(f'OK: {len(expected)} files/links verified; {added} additional files. GTK4 deployment links verified.')
    print('Packages, Cargo dependencies, Python runtime and translation models require Internet on first installation.')
    return 0


if __name__ == '__main__':
    sys.exit(main())

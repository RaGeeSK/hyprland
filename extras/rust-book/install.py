#!/usr/bin/env python3
"""Download and build the Russian Rust Book, without root or a background service."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request

SOURCE_REV = '1bec6512e7475b20919b6266dc8596ba71298ff9'
LISTINGS_REV = 'f2a78f64b668f63f581203c6bac509903f7c00ee'
MDBOOK_VERSION = 'v0.4.52'
REPO = Path(__file__).resolve().parents[2]
DATA = Path(os.environ.get('XDG_DATA_HOME', str(Path.home() / '.local/share'))) / 'rust-book'
CACHE = Path(os.environ.get('XDG_CACHE_HOME', str(Path.home() / '.cache'))) / 'rust-book-install'


def download(url, target):
    request = urllib.request.Request(url, headers={'User-Agent': 'teto-dots-rust-book'})
    with urllib.request.urlopen(request, timeout=90) as response, target.open('wb') as output:
        shutil.copyfileobj(response, output)


def main():
    CACHE.mkdir(parents=True, exist_ok=True)
    DATA.mkdir(parents=True, exist_ok=True)
    arch = {'x86_64': 'x86_64', 'aarch64': 'aarch64'}.get(platform.machine())
    if not arch:
        raise SystemExit('Supported architectures: x86_64 and aarch64.')
    name = f'mdbook-{MDBOOK_VERSION}-{arch}-unknown-linux-gnu.tar.gz'
    metadata = CACHE / 'release.json'
    download(f'https://api.github.com/repos/rust-lang/mdBook/releases/tags/{MDBOOK_VERSION}', metadata)
    asset = next(item for item in json.loads(metadata.read_text())['assets'] if item['name'] == name)
    digest = asset.get('digest', '')
    if not digest.startswith('sha256:'):
        raise SystemExit('Release has no SHA256 digest; refusing an unverified executable.')
    archive = CACHE / name
    if not archive.is_file() or hashlib.sha256(archive.read_bytes()).hexdigest() != digest[7:]:
        print('Downloading verified mdBook...', flush=True)
        download(asset['browser_download_url'], archive)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != digest[7:]:
        raise SystemExit('mdBook checksum mismatch.')
    with tempfile.TemporaryDirectory(prefix='build-', dir=CACHE) as temporary:
        work = Path(temporary)
        with tarfile.open(archive) as package:
            package.extractall(work / 'mdbook', filter='data')
        executable = work / 'mdbook/mdbook'
        executable.chmod(0o755)
        source = work / 'source.tar.gz'
        print('Downloading Russian translation...', flush=True)
        download(f'https://codeload.github.com/rust-lang-ru/book/tar.gz/{SOURCE_REV}', source)
        with tarfile.open(source) as package:
            package.extractall(work / 'source', filter='data')
        root = next((work / 'source').iterdir())
        book = root / 'rustbook-ru'
        # Translation still refers to the pre-async chapter numbering. Its
        # bundled English listings have been renumbered; restore missing files
        # from a pinned, matching historical upstream snapshot.
        historical = work / 'historical.tar.gz'
        download(f'https://codeload.github.com/rust-lang/book/tar.gz/{LISTINGS_REV}', historical)
        with tarfile.open(historical) as package:
            package.extractall(work / 'historical', filter='data')
        old = next((work / 'historical').iterdir())
        for chapter in (book / 'src').rglob('*.md'):
            for include in re.findall(r'\{\{#(?:rustdoc_)?include\s+([^}\s]+)', chapter.read_text()):
                reference = include.split(':')[0]
                destination = chapter.parent / reference
                if destination.exists():
                    continue
                relative = destination.resolve().relative_to((root / 'rustbook-en').resolve())
                original = old / relative
                if not original.is_file():
                    raise SystemExit(f'Missing source example: {reference}')
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(original, destination)
        config = book / 'book.toml'
        text = config.read_text().replace('"theme/2018-edition.css"]', '"theme/2018-edition.css", "ashen.css"]')
        text += '\ndefault-theme = "coal"\npreferred-dark-theme = "coal"\n'
        config.write_text(text)
        shutil.copy2(REPO / '.config/rust-book/ashen.css', book / 'ashen.css')
        result = subprocess.run([str(executable), 'build', str(book)], text=True, capture_output=True)
        if result.returncode or '[ERROR]' in result.stderr:
            raise SystemExit('Book build failed:\n' + result.stderr[:6000])
        output = book / 'book'
        if not (output / 'index.html').is_file():
            raise SystemExit('mdBook did not produce index.html.')
        # Upstream assumes a full rustdoc tree next to the book. Direct links
        # to std/reference/nomicon must point online in a standalone copy.
        for page in output.glob('*.html'):
            html = page.read_text()
            html = re.sub(r'href="\.\./(std|reference|nomicon)/',
                          r'href="https://doc.rust-lang.org/stable/\1/', html)
            if '{{#include' in html or '{{#rustdoc_include' in html:
                raise SystemExit(f'Unexpanded code include in {page.name}')
            page.write_text(html)
        for name in ['LICENSE-MIT', 'LICENSE-APACHE', 'COPYRIGHT']:
            shutil.copy2(root / name, output / name)
        (output / 'source.json').write_text(json.dumps({
            'source': 'https://github.com/rust-lang-ru/book',
            'revision': SOURCE_REV, 'listings_revision': LISTINGS_REV,
            'mdbook': MDBOOK_VERSION,
        }, indent=2) + '\n')
        # Build fully before replacing an existing installation.
        with tempfile.TemporaryDirectory(prefix='.install-', dir=DATA) as stage:
            staged = Path(stage) / 'book'
            shutil.copytree(output, staged)
            target = DATA / 'book'
            previous = DATA / 'book.previous'
            if target.exists():
                if previous.exists():
                    shutil.rmtree(previous)
                target.rename(previous)
            staged.rename(target)
    for source, target in [
        (REPO / '.local/bin/rust-book', Path.home() / '.local/bin/rust-book'),
        (REPO / '.config/rust-book/ashen.css', Path(os.environ.get('XDG_CONFIG_HOME', str(Path.home() / '.config'))) / 'rust-book/ashen.css'),
    ]:
        target.parent.mkdir(parents=True, exist_ok=True)
        if source.resolve() != target.resolve():
            shutil.copy2(source, target)
    print('Ready. Run: rust-book', flush=True)


if __name__ == '__main__':
    main()

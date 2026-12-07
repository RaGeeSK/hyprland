"""Download/verify local OCR and translation assets. Network is used ONLY here."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import tempfile
import urllib.request
import zipfile

DATA = Path(os.environ.get('SCREEN_TRANSLATOR_DATA', Path.home() / '.local/share/screen-translator'))
ASSETS = [
    ('tessdata/eng.traineddata', 'https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/87416418657359cb625c412a48b6e1d6d41c29bd/eng.traineddata', '7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2'),
    ('tessdata/rus.traineddata', 'https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/87416418657359cb625c412a48b6e1d6d41c29bd/rus.traineddata', 'e16e5e036cce1d9ec2b00063cf8b54472625b9e14d893a169e2b0dedeb4df225'),
]
MODEL_URL = 'https://argos-net.com/v1/translate-en_ru-1_9.argosmodel'
MODEL_SHA = '591d743ae103752b88ffc38785c50421320f4eff93c8967e0d3d2e14d4e27811'


def download(url, target, digest):
    if target.is_file() and hashlib.sha256(target.read_bytes()).hexdigest() == digest:
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=target.parent, delete=False) as out:
        temporary = Path(out.name)
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                shutil.copyfileobj(response, out)
            out.close()
            if hashlib.sha256(temporary.read_bytes()).hexdigest() != digest:
                raise RuntimeError('Checksum mismatch: ' + target.name)
            temporary.replace(target)
        finally:
            temporary.unlink(missing_ok=True)


def main():
    DATA.mkdir(parents=True, exist_ok=True)
    for name, url, digest in ASSETS:
        print('OCR:', name, flush=True)
        download(url, DATA / name, digest)
    model = DATA / 'packages/translate-en_ru-1_9'
    if not (model / 'model/model.bin').is_file():
        with tempfile.TemporaryDirectory(dir=DATA) as temporary:
            archive = Path(temporary) / 'model.zip'
            print('Downloading EN → RU model…', flush=True)
            download(MODEL_URL, archive, MODEL_SHA)
            with zipfile.ZipFile(archive) as package:
                root = Path(temporary).resolve()
                for entry in package.infolist():
                    path = (root / entry.filename).resolve()
                    if not path.is_relative_to(root):
                        raise RuntimeError('Unsafe archive path')
                package.extractall(root)
            extracted = root / 'translate-en_ru-1_9'
            metadata = json.loads((extracted / 'metadata.json').read_text())
            assert (metadata['from_code'], metadata['to_code']) == ('en', 'ru')
            model.parent.mkdir(exist_ok=True)
            if model.exists():
                shutil.rmtree(model)
            shutil.move(extracted, model)
    print('Offline resources ready.', flush=True)


if __name__ == '__main__':
    main()

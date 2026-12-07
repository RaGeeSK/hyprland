"""Local OCR and translation. One JSON event per stdout line; no text logging."""
import argparse
import io
import json
import os
from pathlib import Path
import sys

DATA = Path(os.environ.get('SCREEN_TRANSLATOR_DATA', Path.home() / '.local/share/screen-translator'))
os.environ['OMP_NUM_THREADS'] = '4'


def emit(**event):
    print(json.dumps(event, ensure_ascii=False), flush=True)


def detect(text):
    from lingua import Language, LanguageDetectorBuilder
    if not any(c.isalpha() for c in text):
        return 'unknown'
    detector = LanguageDetectorBuilder.from_languages(Language.ENGLISH, Language.RUSSIAN).build()
    lang = detector.detect_language_of(text)
    return {Language.ENGLISH: 'en', Language.RUSSIAN: 'ru'}.get(lang, 'unknown')


def ocr(image):
    from PIL import Image, ImageOps
    import tesserocr
    image = Image.open(io.BytesIO(image)).convert('RGB')
    if image.width < 1600 and image.height < 1200:
        image = image.resize((image.width * 2, image.height * 2), Image.Resampling.LANCZOS)
    image = ImageOps.grayscale(image)
    # Dark rice themes need black letters on white for reliable OCR.
    if mean_brightness(image) < 127:
        image = ImageOps.invert(image)
    with tesserocr.PyTessBaseAPI(path=str(DATA / 'tessdata'), lang='eng+rus') as api:
        api.SetImage(image)
        text = api.GetUTF8Text().strip()
        if not text:
            api.SetPageSegMode(tesserocr.PSM.SPARSE_TEXT)
            api.SetImage(image)
            text = api.GetUTF8Text().strip()
    return text


def mean_brightness(image):
    from PIL import ImageStat
    return ImageStat.Stat(image).mean[0]


def translate(text):
    import re
    import ctranslate2
    import sentencepiece
    model = DATA / 'packages/translate-en_ru-1_9'
    if not (model / 'model/model.bin').is_file():
        raise RuntimeError('Не установлена модель EN → RU. Запусти setup.sh.')
    metadata = json.loads((model / 'metadata.json').read_text())
    tokenizer = sentencepiece.SentencePieceProcessor(model_file=str(model / 'sentencepiece.model'))
    translator = ctranslate2.Translator(str(model / 'model'), device='cpu', compute_type='int8', inter_threads=1, intra_threads=4)
    translated = []
    for paragraph in re.split(r'\n\s*\n', text):
        paragraph = re.sub(r'\s+', ' ', paragraph).strip()
        if not paragraph:
            continue
        sentences = re.split(r'(?<=[.!?])\s+', paragraph)
        tokens = []
        for sentence in sentences:
            encoded = tokenizer.encode(sentence, out_type=str)
            tokens.extend(encoded[i:i + 192] for i in range(0, len(encoded), 192))
        prefix = metadata.get('target_prefix', '')
        results = translator.translate_batch(tokens, target_prefix=[[prefix]] * len(tokens) if prefix else None,
            beam_size=4, max_batch_size=32, batch_type='tokens', replace_unknowns=True,
            length_penalty=0.2, max_decoding_length=512)
        pieces = []
        for result in results:
            output = result.hypotheses[0]
            if prefix and output and output[0] == prefix:
                output = output[1:]
            pieces.append(tokenizer.decode(output).strip())
        translated.append(' '.join(pieces))
    return '\n\n'.join(translated)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--text', action='store_true')
    parser.add_argument('--language', choices=['auto', 'en', 'ru'], default='auto')
    args = parser.parse_args()
    try:
        text = sys.stdin.read().strip() if args.text else ocr(sys.stdin.buffer.read())
        if not text:
            emit(error='Текст не найден. Выдели область с более крупными буквами.')
            return
        language = detect(text) if args.language == 'auto' else args.language
        emit(source=text, language=language)
        if language == 'unknown':
            emit(error='Не удалось определить язык. Выбери EN или RU.')
        else:
            emit(translation=text if language == 'ru' else translate(text))
    except Exception as error:
        # Exception strings can contain source text. Never include them in logs/UI.
        if isinstance(error, RuntimeError) and str(error).startswith('Не установлена'):
            emit(error=str(error))
        else:
            emit(error='Ошибка локального OCR или модели. Проверь установку через setup.sh.')
        sys.exit(1)


if __name__ == '__main__':
    main()

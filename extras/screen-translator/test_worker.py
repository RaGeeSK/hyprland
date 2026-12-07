import unittest
from unittest.mock import patch
import worker

class LanguageTests(unittest.TestCase):
    def test_languages(self):
        self.assertEqual(worker.detect('Hello, this is an English sentence.'), 'en')
        self.assertEqual(worker.detect('Привет, это предложение на русском языке.'), 'ru')
        self.assertEqual(worker.detect('123 -- ?'), 'unknown')

    def test_russian_does_not_load_translator(self):
        import io
        with patch('sys.argv', ['worker.py', '--text']), patch('sys.stdin', io.StringIO('Привет мир')), patch.object(worker, 'translate') as translate, patch.object(worker, 'emit') as emit:
            worker.main()
        translate.assert_not_called()
        self.assertEqual(emit.call_args.kwargs, {'translation': 'Привет мир'})

    def test_empty_text(self):
        import io
        with patch('sys.argv', ['worker.py', '--text']), patch('sys.stdin', io.StringIO('')), patch.object(worker, 'emit') as emit:
            worker.main()
        self.assertIn('error', emit.call_args.kwargs)

    def test_ocr_dark_and_light(self):
        import io
        from PIL import Image, ImageDraw, ImageFont
        font = ImageFont.truetype('/usr/share/fonts/TTF/DejaVuSans.ttf', 28)
        for bg, fg in [('white', 'black'), ('#0e1116', '#b4b4b4')]:
            image = Image.new('RGB', (640, 120), bg)
            ImageDraw.Draw(image).text((20, 30), 'Hello world. This is a test.', font=font, fill=fg)
            out = io.BytesIO(); image.save(out, format='PNG')
            self.assertIn('Hello world', worker.ocr(out.getvalue()))

if __name__ == '__main__':
    unittest.main()

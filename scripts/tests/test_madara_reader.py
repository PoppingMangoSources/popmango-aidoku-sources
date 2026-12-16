"""Run with Playwright and Chromium to exercise the actual WebView scripts."""
import re
import shutil
import unittest
from pathlib import Path

try:
    from playwright.sync_api import sync_playwright
except ImportError:
    sync_playwright = None

ROOT = Path(__file__).resolve().parents[2]


def script(path, name):
    source = (ROOT / path).read_text()
    return re.search(rf'const {name}: &str = r#"(.*?)"#;', source, re.S)[1]


@unittest.skipUnless(sync_playwright and shutil.which("chromium"), "needs Playwright and Chromium")
class MadaraReader(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.runtime = sync_playwright().start()
        cls.browser = cls.runtime.chromium.launch(executable_path=shutil.which("chromium"))

    @classmethod
    def tearDownClass(cls):
        cls.browser.close()
        cls.runtime.stop()

    def reader(self, source, html, width):
        page = self.browser.new_page(viewport={"width": width, "height": 800})
        self.addCleanup(page.close)
        path = f"sources/en.{source}/src/reader.rs"
        page.set_content(html)
        page.evaluate(script("templates/madara/src/web.rs", "VIEWPORT"))
        page.evaluate(script(path, "SETUP"))
        page.evaluate("window.render = " + script(path, "RENDER_PAGE") + "; void 0")
        return page

    def test_dialogue_fits_page(self):
        for width, font in [(390, 9.12), (700, 16.7), (390, 80)]:
            with self.subTest(width=width, font=font):
                page = self.reader("manhuarmtl", f"""
                    <style>body {{margin:0}} canvas {{width:100%}}
                    .ocr-k-dialogue {{position:absolute;top:50px;left:100px;
                      width:100px;text-align:center;font:bold {font}px/1.2 sans-serif}}</style>
                    <canvas class="mrm-v10-canvas" data-mrm-state="done" width="700" height="1200"></canvas>
                    <div class="ocr-k-dialogue"><span>Sample dialogue</span></div>
                """, width)
                page.evaluate("""() => {
                    window.drawn = [];
                    const proto = CanvasRenderingContext2D.prototype;
                    const fill = proto.fillText;
                    proto.fillText = function(word, x, y) {
                        drawn.push([word, parseFloat(this.font.match(/[.0-9]+px/)[0]) * this.getTransform().d]);
                        fill.call(this, word, x, y);
                    };
                }""")
                self.assertTrue(page.evaluate("render(0)").startswith("data:image/jpeg"))
                words = page.evaluate("drawn")
                self.assertEqual([word for word, _ in words], ["Sample", "dialogue"])
                for _, size in words:
                    self.assertAlmostEqual(size, min(font * 700 / width, 22.4), delta=0.5)

    def test_offscreen_layout(self):
        page = self.browser.new_page()
        self.addCleanup(page.close)
        page.set_content('<iframe width="0" height="0"></iframe>')
        frame = page.frames[1]
        frame.set_content('<style>body{margin:0}</style><canvas style="width:100%"></canvas>')
        self.assertEqual(frame.evaluate("innerWidth"), 0)
        frame.evaluate(script("templates/madara/src/web.rs", "VIEWPORT"))
        frame.evaluate(script("sources/en.manhuarmtl/src/reader.rs", "SETUP"))
        self.assertEqual(frame.evaluate("document.querySelector('canvas').offsetWidth"), 390)

    def test_retry_and_seek(self):
        page = self.reader("manhuarmtl", """
            <canvas width="30" height="40" class="mrm-v10-canvas" data-mrm-state="done"></canvas>
        """ * 12, 390)
        page.evaluate("""() => {
            const proto = HTMLCanvasElement.prototype;
            const save = proto.toDataURL;
            proto.toDataURL = function() { proto.toDataURL = save; throw Error("retry"); };
        }""")
        self.assertEqual(page.evaluate("render(0).catch(e => e.message)"), "retry")
        for index in [0, 7, 2, 11]:
            self.assertTrue(page.evaluate("i => render(i)", index).startswith("data:image/"))
            self.assertLessEqual(page.evaluate("__mrmPages.size"), 4)

    def test_nested_page_and_placeholder(self):
        page = self.reader("madaradex", """
            <div class="reading-content"><div class="page-break"><div class="mdxr-reader-page">
            <img class="wp-manga-chapter-img"></div></div></div>
        """, 390)
        self.assertEqual(page.evaluate("__aidokuPages().length"), 1)
        page.evaluate("""async () => {
            const c = document.createElement("canvas"), img = document.images[0];
            c.width = c.height = 1;
            img.src = c.toDataURL();
            await img.decode();
            c.width = c.height = 40;
            window.expected = c.toDataURL();
            setTimeout(() => img.src = expected, 120);
        }""")
        self.assertTrue(page.evaluate("async () => await render(0) === expected"))

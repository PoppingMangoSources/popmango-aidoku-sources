"""Run every web view reader's script in a WebKit view that is never shown, as the app does."""
import importlib.util
import os
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("check_webview", ROOT / "scripts/check-webview.py")
webview = importlib.util.module_from_spec(spec)
spec.loader.exec_module(webview)

READY = bool(webview.WebKit2 and os.environ.get("DISPLAY"))
CONSTANT = re.compile(r'const (\w+): &str = r#"(.*?)"#;', re.S)
WAITS_FOR_A_FRAME = """<script>
	window.shown = 'pending';
	requestAnimationFrame(() => { window.shown = 'drawn'; });
</script>"""


def readers():
    """Each Rust file that adds a user script, with its constants that replace the frame callback."""
    for path in sorted([*ROOT.glob("sources/*/src/**/*.rs"), *ROOT.glob("templates/*/src/**/*.rs")]):
        text = path.read_text()
        if "add_user_script(" in text:
            yield path.relative_to(ROOT), [
                script for _name, script in CONSTANT.findall(text) if "requestAnimationFrame" in script]


class HiddenWebViewIsAvailable(unittest.TestCase):
    @unittest.skipUnless(os.environ.get("REQUIRE_WEBKIT"), "only the web view workflow must have WebKitGTK")
    def test_the_workflow_has_webkit(self):
        self.assertTrue(READY, "WebKitGTK or a display is missing, so nothing below ran")


@unittest.skipUnless(READY, "needs WebKitGTK (python3-gi, gir1.2-webkit2-4.1) and a display")
class HiddenWebView(unittest.TestCase):
    def shown(self, script, seconds):
        view = webview.HiddenWebView(script)
        self.addCleanup(view.close)
        view.load_html(WAITS_FOR_A_FRAME)
        return view, view.poll("window.shown", seconds)

    def test_a_page_that_waits_for_a_frame_never_starts(self):
        # The control: if this view drew frames, the test below could not fail.
        view, shown = self.shown(None, 3)
        self.assertIsNone(shown)
        self.assertEqual(view.eval("String([document.hidden, innerWidth])"), "true,0")

    def test_every_reader_script_draws_frames(self):
        for path, scripts in readers():
            with self.subTest(path=str(path)):
                self.assertTrue(scripts, "adds a user script but never replaces requestAnimationFrame")
                for script in scripts:
                    self.assertEqual(self.shown(script, 5)[1], "drawn")


if __name__ == "__main__":
    unittest.main()

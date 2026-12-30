"""The scripts that keep the skill's code references in step with the code they describe."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), SCRIPTS / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


patterns = load("check-patterns")
capabilities = load("aidoku-capabilities")
starter = load("starter")

QUOTE = """Text.

```rust upstream:sources/en.example/src/lib.rs
fn first() {
	one();
	// ...
	three();
}
```

```sh
not quoted
```
"""


class PatternTests(unittest.TestCase):
    def test_quote_must_match_in_order(self):
        [(ref, path, runs)] = patterns.quoted(QUOTE)
        self.assertEqual((ref, path), ("upstream", "sources/en.example/src/lib.rs"))
        code = "mod a;\n\tfn first() {\n\t\tone();\n\t\ttwo();\n\n\t\tthree();\n\t}\n"
        self.assertIsNone(patterns.missing(code, runs))
        self.assertEqual(patterns.missing(code.replace("three", "four"), runs), "three();")
        self.assertEqual(patterns.missing("three();\n}\nfn first() {\none();\n", runs), "three();")
        self.assertEqual(patterns.missing(code.replace("one();", "one();\n\t\tnew();").replace("{\n", "{\n\t\tx();\n"), runs), "fn first() {")


VERIFY = """
Import {
	module: "js",
	// webview_old crashes until 0.9
	name: "webview_eval_async" | "webview_get_cookies",
	..
} => FullVersion::new(0, 9, 0),
Export {
	name: "process_cover_image",
	..
} => FullVersion::new(0, 9, 0),
"""
CODE = {
    "macros/mod.rs": "\t(@single Home) => {\n\t(@single DeepLinkHandler) => {\n",
    "structs/home.rs": "pub enum HomeComponentValue {\n\t/// Doc.\n\tScroller {\n\t\tentries: Vec<Link>,\n\t},\n\tLinks(Vec<Link>),\n}\n",
    "structs/mod.rs": "pub enum PageContent {\n\tText(String),\n}\n",
    "structs/setting.rs": '\t\t\tSelf::Toggle { .. } => "switch",\n\t\t\tSelf::Button => "button",\n',
    "filters.schema.json": '\t"const": "multi-select",\n',
    "verify.rs": VERIFY,
}
TABLE = """## Traits

| Name | What it does | Newest merged examples |
|---|---|---|
| `Home` | The home page | `en.old` |
| `Gone` | Dropped | none yet |

## Newer functions

| Name | What it does | App |
|---|---|---|
| `js::webview_eval_async` | Runs a promise | 0.8.4 |
"""


class CapabilityTests(unittest.TestCase):
    def setUp(self):
        self.code = capabilities.offered(CODE)

    def test_reads_every_kind_from_the_code(self):
        self.assertEqual({title: list(names) for title, names in self.code.items()}, {
            "Traits": ["Home", "DeepLinkHandler"],
            "Home components": ["Scroller", "Links"],
            "Filters": ["multi-select"],
            "Settings": ["switch", "button"],
            "Page contents": ["Text"],
            "Newer functions": ["js::webview_eval_async", "js::webview_get_cookies", "process_cover_image"],
        })

    def test_reports_new_gone_undescribed_and_outdated_rows(self):
        found = capabilities.problems(TABLE, self.code)
        for expected in ("Traits: DeepLinkHandler is new and has no row", "Traits: Gone is gone from aidoku-rs",
                         "Newer functions: js::webview_eval_async needs 0.9.0, not 0.8.4"):
            self.assertIn(expected, found)

    def test_update_keeps_descriptions_and_leaves_new_rows_failing(self):
        only = {title: self.code[title] for title in ("Traits", "Newer functions")}
        text = capabilities.updated(TABLE, only, lambda title, pattern: "`en.new`")
        self.assertIn("| `Home` | The home page | `en.new` |", text)
        self.assertIn("| `js::webview_eval_async` | Runs a promise | 0.9.0 |", text)
        self.assertNotIn("Gone", text)
        self.assertEqual(capabilities.problems(text, only), [
            "Traits: DeepLinkHandler has no description",
            "Newer functions: js::webview_get_cookies has no description",
            "Newer functions: process_cover_image has no description",
        ])

    def test_moved_code_is_not_read_as_no_capabilities(self):
        self.assertIn("nothing read", capabilities.problems(TABLE, capabilities.offered(CODE | {"macros/mod.rs": ""}))[0])


class StarterTests(unittest.TestCase):
    def fill(self, engine, webview=False, name="Example 2 Scans"):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        source = Path(temp.name)
        (source / "res").mkdir()
        (source / "res/source.json").write_text(json.dumps({"info": {"name": name, "url": "https://site.test/"}}))
        (source / "Cargo.toml").write_text('[dependencies]\naidoku = { git = "g", version = "0.3.0" }')
        with patch.object(starter.subprocess, "run"):
            starter.fill(source, engine, webview)
        return source

    def test_every_engine_fills_in_the_site_and_no_placeholder(self):
        for engine in starter.ENGINES:
            for webview in (False, True):
                source = self.fill(engine, webview)
                code = "".join(path.read_text() for path in (source / "src").iterdir())
                self.assertNotRegex(code, r"STARTER_NAME|StarterSource|example\.com", engine)
                self.assertIn("struct Example2Scans;", code)
                self.assertIn('"https://site.test"', code)
                self.assertEqual("WebView::new" in code, webview)
                version = json.loads((source / "res/source.json").read_text())["info"]["minAppVersion"]
                self.assertEqual(version, "0.8.4" if webview else "0.7.1")

    def test_name_starting_with_a_digit_is_a_valid_struct(self):
        self.assertIn("struct Source7Seas;", (self.fill("html", name="7 Seas") / "src/lib.rs").read_text())


if __name__ == "__main__":
    unittest.main()

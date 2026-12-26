#!/usr/bin/env python3
"""Open a page in a web view that is never shown, as Aidoku does, with a source's own user script.

The app's WKWebView is never added to a window: the page is hidden, `innerWidth` is 0 and no
animation frame is ever drawn. Chromium draws frames even at a zero size, so a reader that waits
for one passes there and loads nothing in the app. WebKitGTK outside a window behaves like the app.

    python3 scripts/check-webview.py sources/en.webnex/src/reader.rs CAPTURE_SCRIPT \\
        https://webnex.cc/read/<chapter> --result "window.__aidokuPages ?? 'pending'"

The result is polled once a second until it is no longer "pending", which is how a source reads it.
Needs `gir1.2-webkit2-4.1 python3-gi xvfb`; without a display, run it under `xvfb-run -a`. Use the
system's Python (`/usr/bin/python3`), since `gi` is built for that one.
"""
import argparse
import os
import re
import sys
import time
from pathlib import Path

try:
    import gi

    gi.require_version("Gtk", "3.0")
    gi.require_version("WebKit2", "4.1")
    from gi.repository import GLib, Gtk, WebKit2
except (ImportError, ValueError):
    WebKit2 = None

USER_AGENT = ("Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 "
              "(KHTML, like Gecko) Mobile/15E148")
STATE = "JSON.stringify({ hidden: document.hidden, width: innerWidth, title: document.title })"


def rust_script(path, name):
    """The text of `const NAME: &str = r#"..."#;` in a Rust file."""
    found = re.search(rf'const {name}: &str = r#"(.*?)"#;', Path(path).read_text(), re.S)
    if not found:
        raise SystemExit(f"{path} has no raw string constant named {name}")
    return found[1]


class HiddenWebView:
    """A web view outside any window, with an optional script that runs before the page's own."""

    def __init__(self, user_script=None):
        if WebKit2 is None:
            raise RuntimeError("needs gir1.2-webkit2-4.1 and python3-gi, run with the system's Python")
        if not Gtk.init_check(None)[0]:
            raise RuntimeError("needs a display: run it under xvfb-run -a")
        context = WebKit2.WebContext.new_ephemeral()
        proxy = os.environ.get("HTTPS_PROXY")
        if proxy:
            context.get_website_data_manager().set_network_proxy_settings(
                WebKit2.NetworkProxyMode.CUSTOM, WebKit2.NetworkProxySettings.new(proxy, None))
        manager = WebKit2.UserContentManager()
        if user_script:
            manager.add_script(WebKit2.UserScript.new(
                user_script, WebKit2.UserContentInjectedFrames.TOP_FRAME,
                WebKit2.UserScriptInjectionTime.START, None, None))
        self.view = WebKit2.WebView(web_context=context, user_content_manager=manager)
        self.view.get_settings().set_user_agent(USER_AGENT)

    @staticmethod
    def wait(done, seconds):
        end = time.monotonic() + seconds
        while not done() and time.monotonic() < end:
            while Gtk.events_pending():
                Gtk.main_iteration_do(False)
            time.sleep(0.01)
        return done()

    def _loaded(self, seconds):
        state = {}
        self.view.connect("load-changed", lambda _view, event: state.update(
            finished=event == WebKit2.LoadEvent.FINISHED))
        self.view.connect("load-failed", lambda _view, _event, url, error: state.update(
            error=f"{url}: {error.message}"))
        self.wait(lambda: state.get("finished") or "error" in state, seconds)
        if "error" in state:
            raise RuntimeError(state["error"])

    def load(self, url):
        """Start loading and return at once, as `WebView::load` does."""
        self.view.load_uri(url)

    def load_html(self, html, url="https://example.com/", seconds=20):
        self.view.load_html(html, url)
        self._loaded(seconds)

    def eval(self, code, seconds=10):
        state = {}

        def finish(view, result):
            try:
                state["value"] = view.evaluate_javascript_finish(result).to_string()
            except GLib.Error as error:
                state["error"] = error.message

        self.view.evaluate_javascript(code, -1, None, None, None, finish)
        if not self.wait(lambda: bool(state), seconds):
            raise RuntimeError("the page did not answer")
        if "error" in state:
            raise RuntimeError(state["error"])
        return state["value"]

    def poll(self, code, seconds):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            value = self.eval(code)
            if value != "pending":
                return value
            self.wait(lambda: False, 1)
        return None

    def close(self):
        self.view.destroy()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("rust_file", help="the file holding the user script")
    parser.add_argument("constant", help="the name of the raw string constant to inject")
    parser.add_argument("urls", nargs="+", metavar="url")
    parser.add_argument("--result", required=True, help='expression that is "pending" until the page is ready')
    parser.add_argument("--seconds", type=int, default=20, help="how long to wait for each page")
    parser.add_argument("--without-script", action="store_true",
                        help="leave the script out, to see what the page does alone")
    args = parser.parse_args()
    script = rust_script(args.rust_file, args.constant)
    failed = 0
    for url in args.urls:
        started = time.monotonic()
        value = None
        try:
            view = HiddenWebView(None if args.without_script else script)
            view.load(url)
            value = view.poll(args.result, args.seconds)
            state = view.eval(STATE)
            view.close()
        except RuntimeError as error:
            state = error
        failed += value is None
        print(f"{'FAIL' if value is None else 'ok'} {time.monotonic() - started:.1f}s {url}\n  page: {state}\n"
              f"  result: {'still pending' if value is None else value[:300]}", flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

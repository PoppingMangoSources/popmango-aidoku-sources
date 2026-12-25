#!/usr/bin/env python3
"""Run template HTTP regressions against a loopback server, without contacting a site."""

import base64
import http.server
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
from urllib.parse import urlsplit


class Responses(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        parts = urlsplit(self.path).path.split("/")
        status = int(parts[2]) if parts[1] == "status" else 200
        content_type = "text/html; charset=utf-8"
        body = "<h1>Unavailable</h1>" + "界" * 300 + "PREFIX_MUST_STOP_BEFORE_THIS"
        if self.path.startswith("/metadata/"):
            kind = parts[2]
            body = f'<div class="postbody"><h1 class="entry-title">Title</h1><div class="tsinfo"><span class="type">{kind}</span></div><div class="comments"><span>Author discussed this story.</span><span>Artist discussed this story.</span></div></div>'
        if self.path.startswith("/type-link/"):
            body = f'<div class="postbody"><h1 class="entry-title">Title</h1><a class="type" href="/manga/?order=title&amp;type={parts[2]}"></a></div>'
        if self.path.startswith("/genres/"):
            tags = "".join(f"<a>{tag}</a>" for tag in parts[2].split(","))
            body = f'<div class="postbody"><h1 class="entry-title">Title</h1><div class="mgen">{tags}</div></div>'
        if self.path in {"/novel", "/novel-cached", "/novel-bad-base64", "/novel-bad-utf8"}:
            script = 'ts_reader.run({"is_novel":true,"images":[]})'
            body = '<div id="readerarea"><p><strong>First<br>Second</strong></p><p><em>Third</em></p></div>'
            if self.path != "/novel":
                data = script.encode() + (b"\xff" if self.path == "/novel-bad-utf8" else b"")
                encoded = base64.b64encode(data).decode()
                if self.path == "/novel-bad-base64":
                    encoded += "!"
                body += f'<script src="data:text/javascript;base64,{encoded}"></script>'
            if self.path != "/novel-cached":
                body += f"<script>{script}</script>"
        if self.path in {"/images", "/images-cached"}:
            script = 'ts_reader.run({"images":["https://example.com/1.jpg","https://example.com/2.jpg"]})'
            if self.path == "/images-cached":
                encoded = base64.b64encode(script.encode()).decode()
                body = f'<script src="data:text/javascript;base64,{encoded}"></script>'
            else:
                body = f"<script>{script}</script>"
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.end_headers()
        self.wfile.write(body.encode())

    def log_message(self, *_args):
        pass


def run(crate):
    root = Path(__file__).resolve().parents[1]
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Responses) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            result = subprocess.run(
                ["cargo", "test", "review_http_", "--", "--ignored", "--nocapture"],
                cwd=root / crate,
                env={**os.environ, "AIDOKU_HTTP_TEST_URL": base, "NO_PROXY": "127.0.0.1"},
                capture_output=True, text=True, timeout=180,
            )
        finally:
            server.shutdown()
            thread.join()
    print(result.stdout, end="")
    print(result.stderr, end="")
    if result.returncode:
        return result.returncode
    lines = result.stdout.splitlines()
    for status in (403, 404, 429, 503, 522):
        if not any(line.startswith(f"URL: {base}/status/{status}") and
                   f'; HTTP {status}; Content-Type: Some("text/html; charset=utf-8"); body prefix: Some("<h1>Unavailable</h1>' in line
                   for line in lines):
            raise AssertionError(f"Missing HTTP {status} diagnostics for {crate}")
    if "PREFIX_MUST_STOP_BEFORE_THIS" in result.stdout:
        raise AssertionError("Response prefix was not bounded")
    for line in result.stdout.splitlines():
        if "; body prefix: Some(" in line:
            prefix = json.loads(line.split("; body prefix: Some(", 1)[1][:-1])
            if len(prefix) > 240:
                raise AssertionError("Response preview exceeded 240 Unicode characters")
            if prefix.startswith("<h1>Unavailable</h1>") and len(prefix) != 240:
                raise AssertionError("Expected exactly 240 Unicode characters in the long preview")
    return 0


if __name__ == "__main__":
    crates = sys.argv[1:] or ["templates/mangathemesia"]
    if any(crate != "templates/mangathemesia" for crate in crates):
        raise SystemExit("Expected templates/mangathemesia")
    results = [run(crate) for crate in crates]
    raise SystemExit(int(any(results)))

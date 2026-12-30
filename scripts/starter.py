#!/usr/bin/env python3
"""Fills a scaffolded source with starting code for the way its site is built.

Engines are the folders beside `common` in scripts/starters: json-api, nextjs (flight data in the
page's scripts), graphql and html. --webview replaces the reader with one that opens the chapter in
a web view. The code compiles as it stands, but every url, field and selector in it is a
placeholder to replace with what the site sends; patterns.md in the aidoku-source skill says which
merged source to read for each.

Usage: scripts/starter.py <id> <engine> [--webview]
       scripts/starter.py --check      builds and lints every engine in a scratch directory
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STARTERS = Path(__file__).resolve().parent / "starters"
ENGINES = sorted(path.name for path in STARTERS.iterdir() if path.name not in {"common", "webview"})
SERDE = '''serde = { version = "1", default-features = false, features = ["derive", "alloc"] }
serde_json = { version = "1", default-features = false, features = ["alloc"] }
'''


def fill(source: Path, engine: str, webview: bool) -> None:
    info = json.loads((source / "res/source.json").read_text())
    name, url = info["info"]["name"], info["info"]["url"].rstrip("/")
    struct = "".join(word[0].upper() + word[1:] for word in re.findall(r"[A-Za-z0-9]+", name))
    if not struct or struct[0].isdigit():
        struct = f"Source{struct}"
    files = {}
    for layer in ["common", engine] + ["webview"] * webview:
        for path in (STARTERS / layer).rglob("*"):
            if path.is_file():
                files[path.relative_to(STARTERS / layer)] = path.read_text()
    models = files.get(Path("src/models.rs"))
    if webview and models:
        # The page list this models comes out of the web view instead.
        files[Path("src/models.rs")] = re.sub(
            r"\n#\[derive\(Deserialize\)\]\npub struct (?:ReaderPages|PagesData) \{.*?\n\}\n", "", models, flags=re.S)
    modules = sorted(path.stem for path in files if path.suffix == ".rs" and path.stem not in {"lib", "test"})
    head = "#![no_std]\n" + "".join(f"mod {module};\n" for module in modules) + "#[cfg(test)]\nmod test;\n\n"
    files[Path("src/lib.rs")] = head + files[Path("src/lib.rs")]
    # Reading a page as HTML borrows the response; reading JSON takes it.
    borrows = "search_page(response: &Response)" in files[Path("src/api.rs")]
    for path, text in files.items():
        if borrows:
            text = text.replace("search_page(search_request", "search_page(&search_request")
            text = text.replace(".and_then(search_page)", ".and_then(|response| search_page(&response))")
        text = text.replace("StarterSource", struct).replace("STARTER_NAME", name).replace("https://example.com", url)
        (source / path).parent.mkdir(parents=True, exist_ok=True)
        (source / path).write_text(text)
    # The CLI leaves the manifest without its final newline.
    manifest = (source / "Cargo.toml").read_text().rstrip("\n") + "\n"
    if any("serde" in text for text in files.values()):
        manifest = re.sub(r'(aidoku = \{ git = "[^"]+", version = "[^"]+") \}\n',
                          lambda found: f'{found.group(1)}, features = ["json"] }}\n{SERDE}', manifest, count=1)
        manifest = manifest.replace('features = ["test"]', 'features = ["test", "json"]')
    (source / "Cargo.toml").write_text(manifest)
    # `aidoku verify` dates user scripts to 0.8.4 and date parsing to 0.7.1.
    info["info"]["minAppVersion"] = "0.8.4" if webview else "0.7.1"
    (source / "res/source.json").write_text(json.dumps(info, indent="\t", ensure_ascii=False) + "\n")
    subprocess.run(["cargo", "fmt"], cwd=source, check=True)


def check() -> int:
    """aidoku-rs and the lints move on; the starters have to keep building under both."""
    lints = subprocess.check_output(
        ["bash", "-c", f"source {ROOT}/scripts/source-lints.sh; printf '%s\\n' \"${{SOURCE_LINTS[@]}}\""], text=True).split()
    failed = 0
    with tempfile.TemporaryDirectory() as work:
        environment = os.environ | {"CARGO_TARGET_DIR": f"{work}/target"}
        for engine, webview in [(engine, webview) for engine in ENGINES for webview in (False, True)]:
            source = Path(work) / "sources/en.example"
            shutil.rmtree(source, ignore_errors=True)
            subprocess.run(["aidoku", "init", str(source), "-n", "Example", "-u", "https://example.com",
                            "-l", "en", "-c", "safe"], check=True, stdout=subprocess.DEVNULL)
            shutil.copy(ROOT / "rust-toolchain.toml", work)
            shutil.copy(ROOT / "rustfmt.toml", work)
            fill(source, engine, webview)
            result = subprocess.run(["cargo", "clippy", "-q", "--tests", "--target", "wasm32-unknown-unknown",
                                     "--", "-D", "warnings", *lints], cwd=source, env=environment)
            plain = subprocess.run(["cargo", "clippy", "-q", "--target", "wasm32-unknown-unknown",
                                    "--", "-D", "warnings", *lints], cwd=source, env=environment)
            rules = subprocess.run([sys.executable, str(ROOT / "scripts/check-sources.py"), "--repo", work,
                                    "--upstream", "en.example"], capture_output=True, text=True)
            findings = [line for line in rules.stdout.splitlines() if line.startswith(("FAIL", "NOTE")) and "icon.png" not in line]
            passed = not (result.returncode or plain.returncode or findings)
            failed += not passed
            print(f"{'ok  ' if passed else 'FAIL'} {engine}{' --webview' if webview else ''}")
            print("".join(f"     {line}\n" for line in findings), end="")
    return bool(failed)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("id", nargs="?")
    parser.add_argument("engine", nargs="?", choices=ENGINES)
    parser.add_argument("--webview", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.check:
        return check()
    if not args.id or not args.engine:
        parser.error("give a source id and an engine, or --check")
    root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
    source = root / "sources" / args.id
    if not (source / "res/source.json").exists():
        sys.exit(f"sources/{args.id} does not exist; run scripts/new-source.sh first")
    if "AidokuError::Unimplemented" not in (source / "src/lib.rs").read_text():
        sys.exit(f"sources/{args.id} already has code of its own; the starter would replace it")
    fill(source, args.engine, args.webview)
    print(f"Filled sources/{args.id} from the {args.engine} starter. Every url, field and selector is a placeholder.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

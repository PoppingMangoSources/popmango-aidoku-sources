#!/usr/bin/env python3
"""Keeps the skill's references/capabilities.md in step with what Aidoku offers a source.

Reads aidoku-rs for the traits a source can register, the home components, filter and setting
kinds, page contents, and the app version each newer function needs, then compares them with the
tables. It fails when Aidoku has one the tables lack, when a table names one that is gone, when a
row has no description, or when a version is wrong.

--update adds and removes rows, and refreshes the versions and the merged sources named as
examples. A new row still fails until somebody describes it.

Usage: scripts/aidoku-capabilities.py [--update]
"""

import argparse
import importlib.util
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / ".claude/skills/aidoku-source/references/capabilities.md"
AIDOKU_RS = "https://github.com/Aidoku/aidoku-rs.git"
EXAMPLES = 3
TABLE = re.compile(r"(^## (.+?)\n(?:(?!^## |^\|).*\n)*?)((?:^\|.*\n)+)", re.M)


def variants(code: str, enum: str) -> list[str]:
    body = re.search(rf"pub enum {enum} \{{\n(.*?)^\}}", code, re.S | re.M)
    return re.findall(r"^\t(\w+)(?: \{|\(|,)", body[1], re.M) if body else []


def versions(code: str) -> dict[str, str]:
    """The imports and exports `aidoku verify` ties to an app version."""
    found = {}
    for kind, body, version in re.findall(
        r"(Import|Export) \{(.*?)\} => FullVersion::new\(([\d, ]+)\)", code, re.S
    ):
        body = re.sub(r"//.*", "", body)
        module = re.search(r'module:\s*"(\w+)"', body)
        for name in re.findall(r'"(\w+)"', body.split("name:")[1]):
            label = f"{module[1]}::{name}" if module else name
            found[label] = ".".join(version.replace(" ", "").split(","))
    return found


def offered(code: dict[str, str]) -> dict[str, dict[str, str]]:
    """Each table's rows: the name, and the regex or version that goes with it."""
    traits = re.findall(r"^\t\(@single (\w+)\) =>", code["macros/mod.rs"], re.M)
    settings = re.findall(r'^\t\t\tSelf::\w+(?: \{ \.\. \})? => "([\w-]+)"', code["structs/setting.rs"], re.M)
    filters = re.findall(r'"const": "([\w-]+)"', code["filters.schema.json"])
    return {
        "Traits": {name: rf"^impl\b.* {name} for " for name in traits},
        "Home components": {
            name: rf"HomeComponentValue::{name}\b" for name in variants(code["structs/home.rs"], "HomeComponentValue")
        },
        "Filters": {name: rf'"type":\s*"{name}"' for name in filters},
        "Settings": {name: rf'"type":\s*"{name}"' for name in settings},
        "Page contents": {
            name: rf"PageContent::(?:{name}\b|{name.lower()}(?:_context)?\()"
            for name in variants(code["structs/mod.rs"], "PageContent")
        },
        "Newer functions": versions(code["verify.rs"]),
    }


def rows(table: str) -> dict[str, list[str]]:
    found = {}
    for line in table.splitlines()[2:]:
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        found[cells[0].strip("`")] = cells[1:]
    return found


def problems(text: str, code: dict[str, dict[str, str]]) -> list[str]:
    tables = {title: rows(table) for _, title, table in TABLE.findall(text)}
    found = []
    for title, names in code.items():
        if not names:
            found.append(f"{title}: nothing read from aidoku-rs; its code moved, so fix this script")
        table = tables.get(title, {})
        found += [f"{title}: {name} is new and has no row" for name in names if name not in table]
        found += [f"{title}: {name} is gone from aidoku-rs" for name in table if name not in names]
        found += [f"{title}: {name} has no description" for name, cells in table.items() if not cells[0]]
        if title == "Newer functions":
            found += [
                f"{title}: {name} needs {names[name]}, not {cells[1]}"
                for name, cells in table.items()
                if name in names and cells[1] != names[name]
            ]
    return found


def updated(text: str, code: dict[str, dict[str, str]], examples) -> str:
    def rewrite(match: re.Match) -> str:
        title, table = match[2], match[3]
        if title not in code:
            return match[0]
        old = rows(table)
        lines = table.splitlines()[:2]
        for name, value in code[title].items():
            text = old.get(name, [""])[0]
            last = value if title == "Newer functions" else examples(title, value)
            lines.append(f"| `{name}` | {text} | {last} |")
        return match[1] + "\n".join(lines) + "\n"

    return TABLE.sub(rewrite, text)


def merged_examples():
    """Finds the merged sources, newest changed first, that match a regex."""
    spec = importlib.util.spec_from_file_location("upstream_usage", ROOT / "scripts/upstream-usage.py")
    usage = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(usage)
    usage.git("fetch", "-q", "https://github.com/Aidoku-Community/sources.git", f"+main:refs/remotes/{usage.REF}")
    dates, rust = usage.last_touched(), usage.upstream_files()
    resources = {}
    for title, file in (("Filters", "filters.json"), ("Settings", "settings.json")):
        listed = usage.git("grep", "--full-name", "-z", "-n", "", usage.REF, "--", f"sources/*/res/{file}")
        resources[title] = {}
        for line in listed.decode(errors="ignore").splitlines():
            path, _, content = line.split("\0", 2) if line.count("\0") >= 2 else ("", "", "")
            path = path.split(":", 1)[-1]
            resources[title][path] = resources[title].get(path, "") + content + "\n"

    def examples(title: str, pattern: str) -> str:
        found = usage.usage(resources.get(title, rust), pattern)
        newest = sorted(found, key=lambda source: (dates.get(source, ""), source), reverse=True)
        return ", ".join(f"`{source}`" for source in newest[:EXAMPLES]) or "none yet"

    return examples


def read_aidoku_rs() -> dict[str, dict[str, str]]:
    with tempfile.TemporaryDirectory() as work:
        subprocess.run(["git", "clone", "-q", "--depth", "1", AIDOKU_RS, work], check=True)
        crates = Path(work) / "crates"
        paths = {
            name: crates / "lib/src" / name
            for name in ("macros/mod.rs", "structs/mod.rs", "structs/home.rs", "structs/setting.rs")
        }
        paths["filters.schema.json"] = crates / "cli/src/supporting/schema/filters.schema.json"
        paths["verify.rs"] = crates / "cli/src/commands/verify.rs"
        return offered({name: path.read_text() for name, path in paths.items()})


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--update", action="store_true")
    args = parser.parse_args()
    code = read_aidoku_rs()
    if args.update:
        REFERENCE.write_text(updated(REFERENCE.read_text(), code, merged_examples()))
    found = problems(REFERENCE.read_text(), code)
    for problem in found:
        print(f"CHANGED {problem}")
    print(f"{sum(map(len, code.values()))} capabilities, {len(found)} to fix")
    return bool(found)


if __name__ == "__main__":
    sys.exit(main())

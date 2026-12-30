#!/usr/bin/env python3
"""Checks that the code quoted in the skill's references/patterns.md is still what it quotes.

A quoted block names where it comes from in its fence, for example
```rust upstream:sources/en.webnex/src/reader.rs. `upstream` is Aidoku-Community's main, `main` this
checkout, and anything else a commit, for code that has since been replaced. Lines are compared
without their indentation; a line holding only `// ...` or `...` stands for code left out.

Run it after fetching upstream. A changed `upstream` block means a merged source now does it another
way: read the new code, then update the block and the text around it.

Usage: scripts/check-patterns.py
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / ".claude/skills/aidoku-source/references/patterns.md"
UPSTREAM = "https://github.com/Aidoku-Community/sources.git"
BLOCK = re.compile(r"^```\w+ ([\w./-]+):(\S+)\n(.*?)^```$", re.S | re.M)


def quoted(text: str) -> list[tuple[str, str, list[list[str]]]]:
    """Each block's ref and path, with its runs of consecutive lines."""
    blocks = []
    for ref, path, body in BLOCK.findall(text):
        runs: list[list[str]] = [[]]
        for line in map(str.strip, body.splitlines()):
            if line in {"// ...", "..."}:
                runs.append([])
            elif line:
                runs[-1].append(line)
        blocks.append((ref, path, [run for run in runs if run]))
    return blocks


def missing(code: str, runs: list[list[str]]) -> str | None:
    """The first quoted run the code no longer has after the one before it."""
    lines = [line.strip() for line in code.splitlines() if line.strip()]
    at = 0
    for run in runs:
        found = next((i for i in range(at, len(lines) - len(run) + 1) if lines[i : i + len(run)] == run), None)
        if found is None:
            return run[0]
        at = found + len(run)
    return None


def read(ref: str, path: str) -> str | None:
    if ref == "main":
        return (ROOT / path).read_text() if (ROOT / path).exists() else None
    commit = "refs/remotes/upstream/main" if ref == "upstream" else ref
    result = subprocess.run(["git", "-C", str(ROOT), "show", f"{commit}:{path}"], capture_output=True, text=True)
    return None if result.returncode else result.stdout


def main() -> int:
    subprocess.run(["git", "-C", str(ROOT), "fetch", "-q", UPSTREAM, "+main:refs/remotes/upstream/main"], check=True)
    blocks = quoted(REFERENCE.read_text())
    changed = 0
    for ref, path, runs in blocks:
        code = read(ref, path)
        gone = "the file is gone" if code is None else missing(code, runs)
        if gone:
            changed += 1
            print(f"CHANGED {ref}:{path}: {gone}")
    print(f"{len(blocks)} quoted block(s), {changed} changed")
    return bool(changed) or not blocks


if __name__ == "__main__":
    sys.exit(main())

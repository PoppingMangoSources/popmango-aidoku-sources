import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
STUB = """#!/bin/sh
echo "$(basename "$0") $1 $(basename "$PWD")" >> "$CALLS"
[ "$(basename "$0") $1" != "aidoku package" ] || echo package > package.aix
"""


class TemplateLintTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / "repo"
        self.calls = Path(temp.name) / "calls"
        bin = Path(temp.name) / "bin"
        bin.mkdir()
        for name in ("cargo", "aidoku", "rustup"):
            (bin / name).write_text(STUB)
            (bin / name).chmod(0o755)
        self.env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.env |= {"PATH": f"{bin}:{os.environ['PATH']}", "CALLS": str(self.calls)}
        for name in ("templates/theirs", "sources/en.example"):
            (self.root / name / "src").mkdir(parents=True)
            (self.root / name / "src/lib.rs").write_text("// code\n")
        (self.root / "templates/theirs/Cargo.toml").write_text('[package]\nname = "theirs"\n')
        self.git("init", "-q")
        self.git("add", "-A")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", "commit", "-qm", "base")
        self.git("update-ref", "refs/remotes/upstream/main", "HEAD")

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.root), *args], check=True, env=self.env, capture_output=True)

    def linted(self, template):
        self.calls.write_text("")
        source = self.root / "sources/en.example"
        (source / "Cargo.toml").write_text(f'[dependencies]\n{template} = {{ path = "../../templates/{template}" }}\n')
        result = subprocess.run([str(SCRIPTS / "verify-source.sh"), str(source)], env=self.env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return f"cargo clippy {template}" in self.calls.read_text()

    def test_template_upstream_lacks_or_differs_from_is_linted_alone(self):
        """Dante's clippy errors reached the push hook: a consumer's lint hides its template's."""
        self.assertFalse(self.linted("theirs"))
        (self.root / "templates/theirs/src/lib.rs").write_text("// changed\n")
        self.assertTrue(self.linted("theirs"))
        ours = self.root / "templates/ours"
        (ours / "src").mkdir(parents=True)
        (ours / "Cargo.toml").write_text('[package]\nname = "ours"\n')
        self.assertTrue(self.linted("ours"))


if __name__ == "__main__":
    unittest.main()

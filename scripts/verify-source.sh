#!/usr/bin/env bash
# Usage: scripts/verify-source.sh /path/to/sources/en.example [--test]
set -euo pipefail
source "$(dirname "$0")/source-lints.sh"
source "$(dirname "$0")/toolchain.sh"
dir=$(cd "${1:?provide a source directory}" && pwd)
test -f "$dir/Cargo.toml"
cd "$dir"
lints=("${SOURCE_LINTS[@]}")
# Code that is upstream's, unchanged (a consumer a template branch only bumps), keeps upstream's gate.
# Hooks export GIT_DIR, which would resolve these paths from the wrong root.
if (
	unset $(git rev-parse --local-env-vars)
	git rev-parse -q --verify refs/remotes/upstream/main >/dev/null &&
		git cat-file -e "refs/remotes/upstream/main:$(git rev-parse --show-prefix)src" 2>/dev/null &&
		git diff --quiet refs/remotes/upstream/main -- src
); then
	lints=()
fi
cargo fmt --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings "${lints[@]}"
# The plain lint skips the test module; lint it too when there is one.
if grep -qs 'aidoku_test' src/*.rs; then
	cargo clippy --tests --target wasm32-unknown-unknown -- -D warnings "${lints[@]}"
fi
RUSTFLAGS=-Dwarnings aidoku package
test -s package.aix
aidoku verify package.aix
if [ "${2:-}" = --test ]; then
	cargo test --target wasm32-unknown-unknown
fi

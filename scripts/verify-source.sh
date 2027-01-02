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
# Clippy hides a path dependency's warnings, so a template that isn't upstream's as it stands is
# linted from its own directory.
for template in $(sed -n 's|.*path = "\.\./\.\./templates/\([a-z0-9_-]*\)".*|\1|p' Cargo.toml); do
	(
		cd "../../templates/$template"
		if (
			unset $(git rev-parse --local-env-vars)
			prefix=$(git rev-parse --show-prefix)
			git cat-file -e "refs/remotes/upstream/main:${prefix}Cargo.toml" 2>/dev/null &&
				git diff --quiet refs/remotes/upstream/main -- src
		); then exit 0; fi
		cargo fmt --check
		cargo clippy --target wasm32-unknown-unknown -- -D warnings
	)
done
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
	# The wasm allocator rechecks its whole heap on every allocation when these are on
	export CARGO_PROFILE_TEST_DEBUG_ASSERTIONS=false
	cargo test --target wasm32-unknown-unknown
fi

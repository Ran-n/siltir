#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/28 01:56:17.189702
#+ Revised: 	2026/12/28 02:18:26.158805
# ------------------------------------------------------------------------------

# Every check of this repository. `bash scripts/ci.sh` runs all that this computer can, before a push;
# .github/workflows/ci.yml runs the same on other people's pull requests, and `ci.sh lint` on Linux too.
# Needs cargo-audit: cargo install cargo-audit --locked.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

lint() {
    cargo fmt --all --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
}

case "${1:-all}" in
    lint) lint ;;
    all)
        lint
        cargo test --locked --workspace
        cargo audit
        ;;
    *)
        echo "usage: ci.sh [lint]" >&2
        exit 2
        ;;
esac
echo "ci.sh: all checks passed"

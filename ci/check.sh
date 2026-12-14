#!/usr/bin/env bash
# Local CI: the full required check suite. Run inside the dev container:
#   scripts/dev.sh ci/check.sh
# Also invoked by .githooks/pre-push. Exits non-zero on the first failure.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

step() {
  printf '\n==> %s\n' "$*"
  "$@"
}

step cargo fmt --all -- --check
step cargo clippy --workspace --all-targets --all-features -- -D warnings
step cargo test --workspace --all-features
step cargo build --workspace --all-features
step cargo deny check
step cargo audit
step tools/complexity/test.sh
step tools/complexity/check.sh

printf '\n==> all checks passed\n'

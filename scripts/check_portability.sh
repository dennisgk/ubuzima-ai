#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
git diff --check
cargo fmt --all --check
cargo test --workspace

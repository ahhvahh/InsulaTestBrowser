#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build
python3 scripts/test-mcp.py target/debug/thalamus

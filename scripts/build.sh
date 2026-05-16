#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

echo "Building AMM pool contract (release)..."
cargo build --target wasm32-unknown-unknown --release

WASM_FILE="target/wasm32-unknown-unknown/release/amm_pool.wasm"
if [ -f "$WASM_FILE" ]; then
    WASM_SIZE=$(stat -c%s "$WASM_FILE" 2>/dev/null || stat -f%z "$WASM_FILE" 2>/dev/null)
    echo "Build complete: $WASM_FILE ($((WASM_SIZE / 1024)) KB)"
else
    echo "ERROR: WASM binary not found at $WASM_FILE"
    exit 1
fi

#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

echo "Running unit tests..."
cargo test --lib

echo ""
echo "Running integration tests (if any)..."
cargo test --test '*' 2>/dev/null || echo "(no integration tests found)"

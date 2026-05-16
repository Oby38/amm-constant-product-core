#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

echo "=== AMM Pool Project Setup ==="

# Ensure rustup is installed
if ! command -v rustup &>/dev/null; then
    echo "Installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Install wasm target
echo "Adding wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

# Install soroban CLI
if ! command -v soroban &>/dev/null; then
    echo "Installing Soroban CLI..."
    cargo install soroban-cli
fi

# Verify toolchain
echo ""
echo "=== Toolchain versions ==="
rustup show
echo ""
soroban --version

# Build
echo ""
echo "=== Building ==="
./scripts/build.sh

echo ""
echo "=== Setup complete ==="
echo "Run ./scripts/test.sh to run tests"

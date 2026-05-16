#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

NETWORK="${1:-testnet}"
ACCOUNT="${SOROBAN_ACCOUNT:-deployer}"
WASM="target/wasm32-unknown-unknown/release/amm_pool.wasm"

if [ ! -f "$WASM" ]; then
    echo "WASM not found. Running build first..."
    ./scripts/build.sh
fi

echo "Deploying to $NETWORK using account $ACCOUNT..."
CONTRACT_ID=$(soroban contract deploy \
    --wasm "$WASM" \
    --source-identity "$ACCOUNT" \
    --network "$NETWORK")

echo "Contract deployed: $CONTRACT_ID"
echo "$CONTRACT_ID" > "$PROJECT_ROOT/.amm-pool-address"
echo "Address saved to .amm-pool-address"

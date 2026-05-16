# Automated Market Maker Constant-Product Core

A Soroban-based constant-product liquidity pool (`x × y = k`) demonstrating deep ledger state manipulation and safe fixed-point math mechanics on Stellar.

## Overview

This contract implements a standard Uniswap v2–style automated market maker (AMM) as a Soroban smart contract. Two reserve assets are held in a single pool; trades execute against the invariant `reserve_a × reserve_b = k`, with a 0.3% fee accruing to liquidity providers.

Designed for educational and production use, the codebase emphasizes:

- **Integer-only math** – no floating point; all ratios and shares use `i128` fixed-point arithmetic.
- **State integrity** – reserve consistency checks before and after every mutation.
- **Frontrunning resistance** – minimum-output assertions on swaps.

## Architecture

```
Contract Storage (Soroban ledger)
│
├── RESERVE_A  → i128    (token A balance)
├── RESERVE_B  → i128    (token B balance)
├── LP_SUPPLY  → i128    (total LP token supply)
├── LP_BALANCE → Map<Address, i128>  (per-provider LP shares)
└── FEE_NUMERATOR → i128 (30 / 10_000 basis points)
```

### Key Invariant

```
reserve_a * reserve_b == k  (modulo fee deductions during swaps)
```

After any `swap` the product `k` must increase or stay equal (fees cause `k` to grow slightly). After `add_liquidity` / `remove_liquidity` the ratio `reserve_a / reserve_b` remains unchanged.

## Core Mechanics

### Liquidity Minting (`add_liquidity`)

```rust
fn add_liquidity(env: Env, provider: Address, amount_a: i128, amount_b: i128) -> i128
```

- If the pool is empty, the first provider sets the ratio and receives `sqrt(amount_a × amount_b)` LP tokens.
- If the pool has reserves, the contract calculates the **optimal contribution**:

  ```
  if amount_a / reserve_a != amount_b / reserve_b:
      excess = min(amount_a, amount_b * reserve_a / reserve_b)
      // proportional contribution is enforced
  ```

- LP shares minted:
  ```
  shares = min(amount_a * LP_SUPPLY / reserve_a, amount_b * LP_SUPPLY / reserve_b)
  ```

- Storage updated: reserves increase, LP supply + provider balance increase.
- Returns the number of LP tokens minted.

### Swapping (`swap`)

```rust
fn swap(env: Env, buyer: Address, token_in: Address, amount_in: i128) -> i128
```

- Determines which reserve corresponds to `token_in` (the **input reserve**) and which is the **output reserve**.
- Applies the 0.3% fee:
  ```
  amount_in_after_fee = amount_in * 997 / 1000
  ```
- Calculates output via constant-product:
  ```
  amount_out = output_reserve * amount_in_after_fee / (input_reserve + amount_in_after_fee)
  ```
- Must satisfy `amount_out >= min_output` (slippage/frontrunning guard, caller-provided via env).
- Adjusts reserves and returns `amount_out`.

### Fee Structure

| Component          | Value         |
|--------------------|---------------|
| Swap fee           | 0.3% (30 bps) |
| Fee numerator      | 997           |
| Fee denominator    | 1000          |

All fees remain in the pool, increasing `k` over time and compensating LPs.

## Issues & Implementation

### Issue #5.1 — Mathematical Precision & Liquidity Minting (200 pts)

**Scope:** `add_liquidity` routine.

- Match provider deposit ratios to current pool ratios.
- Compute LP share distribution with `i128` integer arithmetic — no float.
- Update reserve state atomically.
- Guard against zero-value deposits and integer overflow.

### Issue #5.2 — Swapping Execution Routine (200 pts)

**Scope:** `swap` routine.

- Implement `x × y = k` with fee deduction.
- Accept `token_in` to determine input/output reserves dynamically.
- Validate minimum output constraint from caller.
- Adjust ledger storage and return computed output amount.

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (stable ≥ 1.75)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup)
- Stellar testnet identity (for deployment)

### Build

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Test

```bash
cargo test
```

### Deploy (testnet)

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/amm_constant_product.wasm \
  --source-identity deployer \
  --network testnet
```

## Contract Interface

| Function            | Parameters                                           | Returns   |
|---------------------|------------------------------------------------------|-----------|
| `add_liquidity`     | `provider: Address, amount_a: i128, amount_b: i128`  | `i128`    |
| `swap`              | `buyer: Address, token_in: Address, amount_in: i128` | `i128`    |
| `get_reserves`      | _none_                                               | `(i128, i128)` |
| `get_lp_balance`    | `owner: Address`                                     | `i128`    |
| `get_total_supply`  | _none_                                               | `i128`    |

## Security Considerations

1. **Integer overflow** – All arithmetic uses `i128` checked operations; panics on overflow via Soroban's default overflow-checks.
2. **Frontrunning** – Callers of `swap` must supply a `min_out` bound (enforced as an environment constraint); the contract rejects any trade yielding less output.
3. **Donation attacks** – The LP share formula is proportional to the **lesser** contribution, preventing reserve ratio manipulation from extracting value.
4. **Re-entrancy** – Soroban's single-threaded execution model prevents re-entrancy by construction.
5. **Division rounding** – All divisions round down (toward zero), favoring the pool and preventing LP share inflation.

## License

MIT

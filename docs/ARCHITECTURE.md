# Architecture

## Module Map

```
┌─────────────────────────────────────────────────────┐
│                     lib.rs                          │
│  (crate root — re-exports public API)               │
│                                                      │
│  ┌──────────┐  ┌──────────┐  ┌────────────────────┐ │
│  │ contract │  │  math    │  │      storage       │ │
│  │   .rs    │  │   .rs    │  │       .rs          │ │
│  │          │  │          │  │                    │ │
│  │ AmmPool  │  │ isqrt    │  │ Symbol-keyed KV    │ │
│  │ impl     │──│ compute_ │──│ Instance storage    │ │
│  │          │  │ lp_shares│  │ for pool state     │ │
│  │ add_     │  │ compute_ │  │                    │ │
│  │ liquidity│  │ swap_    │  │ Tuple-keyed Persist │ │
│  │ swap     │  │ output   │  │ for LP balances    │ │
│  └────┬─────┘  └──────────┘  └────────────────────┘ │
│       │                                              │
│  ┌────▼─────┐  ┌──────────┐                         │
│  │  events  │  │  errors  │                         │
│  │   .rs    │  │   .rs    │                         │
│  │          │  │          │                         │
│  │ Publish  │  │ PoolError│                         │
│  │ Soroban  │  │ enum     │                         │
│  │ events   │  │          │                         │
│  └──────────┘  └──────────┘                         │
│                                                      │
│  ┌──────────┐                                        │
│  │  test.rs │  (unit tests, cfg(test) only)          │
│  └──────────┘                                        │
└─────────────────────────────────────────────────────┘
```

## Storage Model

| Key | Type | Storage Tier | Purpose |
|-----|------|-------------|---------|
| `ADMIN` | `Address` | Instance | Contract owner |
| `TKNA` | `Address` | Instance | Token A address |
| `TKNB` | `Address` | Instance | Token B address |
| `RESA` | `i128` | Instance | Reserve A balance |
| `RESB` | `i128` | Instance | Reserve B balance |
| `SUPPLY` | `i128` | Instance | Total LP token supply |
| `FEEN` | `i128` | Instance | Fee numerator (997) |
| `FEED` | `i128` | Instance | Fee denominator (1000) |
| `(BAL, owner)` | `i128` | Persistent | LP token balance per address |

## Data Flow

### add_liquidity

```
Provider → require_auth()
    │
    ├─ Read reserves & total supply from instance storage
    ├─ Compute LP shares (math::compute_lp_shares)
    ├─ Transfer tokens (TokenClient × 2)
    ├─ Write updated reserves & supply
    ├─ Write updated LP balance
    └─ Emit liquidity_added event
```

### swap

```
Buyer → require_auth()
    │
    ├─ Read reserves & token addresses
    ├─ Validate token_in belongs to pool
    ├─ Resolve input/output reserves
    ├─ Apply 0.3% fee
    ├─ Compute output (constant-product)
    ├─ Check min_amount_out (slippage guard)
    ├─ Transfer input tokens in
    ├─ Transfer output tokens out
    ├─ Write updated reserves
    └─ Emit swap_executed event
```

## Fee Application

All swaps apply a 0.3% fee:

```
amount_in_after_fee = amount_in × 997 / 1000
amount_out = output_reserve × amount_in_after_fee
             / (input_reserve + amount_in_after_fee)
```

The fee remains in the pool, causing `k` to increase monotonically with each swap.

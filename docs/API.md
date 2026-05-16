# API Reference

## AmmPool Contract

All functions are exported as Soroban contract entry points.

---

### `initialize`

One-time initialization. Sets pool tokens and fee parameters.

```
initialize(admin: Address, token_a: Address, token_b: Address) -> ()
```

- `admin` — contract administrator address.
- `token_a` — first pool token (Soroban asset contract address).
- `token_b` — second pool token (must differ from token_a).
- Panics with `PoolError::AlreadyInitialized` if called twice.
- Panics with `PoolError::InvalidToken` if tokens are identical.

---

### `add_liquidity`

Deposit tokens and mint LP shares.

```
add_liquidity(provider: Address, amount_a: i128, amount_b: i128) -> i128
```

- `provider` — liquidity provider (must auth).
- `amount_a` — token A amount to deposit (> 0).
- `amount_b` — token B amount to deposit (> 0).
- Returns the number of LP tokens minted.
- Panics with `PoolError::InvalidAmount` if either amount ≤ 0.
- Panics with `PoolError::InsufficientLiquidity` if computed shares ≤ 0.
- Transfers `amount_a` of token A and `amount_b` of token B from `provider` to the pool.

**Share calculation:**

| Condition | Formula |
|-----------|---------|
| First deposit (`supply = 0`) | `shares = sqrt(amount_a × amount_b)` |
| Subsequent deposit | `shares = min(amount_a × supply / reserve_a, amount_b × supply / reserve_b)` |

---

### `remove_liquidity`

Burn LP shares and withdraw proportional tokens.

```
remove_liquidity(provider: Address, shares: i128, min_amount_a: i128, min_amount_b: i128) -> (i128, i128)
```

- `provider` — LP token holder (must auth).
- `shares` — number of LP tokens to burn (> 0).
- `min_amount_a` — minimum token A to accept (slippage guard).
- `min_amount_b` — minimum token B to accept (slippage guard).
- Returns `(amount_a, amount_b)` withdrawn.
- Transfers withdrawn tokens from pool to `provider`.

---

### `swap`

Execute a token swap.

```
swap(buyer: Address, token_in: Address, amount_in: i128, min_amount_out: i128) -> i128
```

- `buyer` — swap initiator (must auth).
- `token_in` — address of the token being sold.
- `amount_in` — amount of `token_in` to sell (> 0).
- `min_amount_out` — minimum output amount (frontrunning protection).
- Returns the amount of the other token received.
- Panics with `PoolError::SlippageExceeded` if `amount_out < min_amount_out`.
- Panics with `PoolError::InvalidToken` if `token_in` is not a pool token.
- Transfers `amount_in` from buyer to pool, then output tokens from pool to buyer.

**Output formula:**

```
amount_in_after_fee = amount_in × 997 / 1000
amount_out = output_reserve × amount_in_after_fee
             / (input_reserve + amount_in_after_fee)
```

---

### `get_reserves`

Return current reserve balances.

```
get_reserves() -> (i128, i128)
```

Returns `(reserve_a, reserve_b)`.

---

### `get_lp_balance`

Return LP token balance for an address.

```
get_lp_balance(owner: Address) -> i128
```

---

### `get_total_supply`

Return total LP token supply.

```
get_total_supply() -> i128
```

---

### `get_k`

Return the current constant product `k = reserve_a × reserve_b`.

```
get_k() -> i128
```

---

### `get_token_a` / `get_token_b`

Return the pool's token addresses.

```
get_token_a() -> Address
get_token_b() -> Address
```

## Error Codes

| Error | Code | Condition |
|-------|------|-----------|
| `AlreadyInitialized` | 1 | `initialize` called twice |
| `InvalidAmount` | 2 | Zero or negative amount |
| `InvalidToken` | 3 | Unknown token in swap or identical tokens on init |
| `InsufficientLiquidity` | 4 | Shares or output rounds to zero |
| `InsufficientBalance` | 5 | LP balance < withdraw amount |
| `InsufficientOutput` | 6 | Swap output rounds to zero |
| `SlippageExceeded` | 7 | Output < `min_amount_out` |

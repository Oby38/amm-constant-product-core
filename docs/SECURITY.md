# Security

## Threat Model & Mitigations

### 1. Integer Overflow / Underflow

- All arithmetic operations use Rust's `checked_add`, `checked_sub`, `checked_mul`, `checked_div`.
- Any overflow causes an immediate panic, preventing silent value corruption.
- Release profile sets `overflow-checks = true` as a defense-in-depth layer.

### 2. Frontrunning (Slippage)

- `swap()` requires `min_amount_out` — the caller specifies the worst acceptable output.
- If the pool state changes between submission and execution (e.g. by a front-runner), the output may fall below the threshold and the transaction reverts.
- `add_liquidity` / `remove_liquidity` can be extended with min/max bounds as needed.

### 3. Donation / Reserve Ratio Manipulation

- LP share calculation uses `min(amount_a * supply / reserve_a, amount_b * supply / reserve_b)`.
- Only the lesser proportional contribution is rewarded, preventing attackers from distorting the ratio to extract value from subsequent depositors.
- The first depositor sets the initial ratio; extreme ratios can be gated at the application layer.

### 4. Re-entrancy

- Soroban executes contracts single-threaded within a transaction.
- No async callbacks or recursive contract invocation patterns exist in this contract.
- The risk is eliminated by platform construction.

### 5. Division Rounding

- All integer divisions round **down** (truncation toward zero).
- This favors the pool over the user:
  - LPs receive slightly fewer shares than a perfect ratio would give.
  - Swappers receive slightly fewer output tokens.
- The accumulated rounding误差 is retained in the pool as a bonus to LPs.

### 6. Token Address Validation

- `initialize()` rejects identical token addresses.
- `swap()` verifies `token_in` matches one of the two known addresses.
- Unknown token calls always revert.

### 7. Authorization

- `require_auth()` is called on the `provider` / `buyer` parameter in every state-mutating function.
- Soroban's built-in authentication ensures only the address owner can act on their behalf.

### 8. WASM Safety

- The release build is compiled with:
  - `panic = "abort"` — no unwinding in WASM.
  - `strip = "symbols"` — minimal binary size.
  - `lto = true` — link-time optimization for security hardening.
- Contract size is enforced in CI (< 64 KB).

## Known Limitations

- No flash loan protection is present (flash loans are not yet supported in Soroban).
- No pausing or emergency stop mechanism (can be added via admin role).
- No cap on total supply (can be added via admin guard).

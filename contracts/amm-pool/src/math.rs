use soroban_sdk::Address;

pub fn checked_add(a: i128, b: i128) -> i128 {
    a.checked_add(b).expect("math: addition overflow")
}

pub fn checked_sub(a: i128, b: i128) -> i128 {
    a.checked_sub(b).expect("math: subtraction underflow")
}

pub fn checked_mul(a: i128, b: i128) -> i128 {
    a.checked_mul(b).expect("math: multiplication overflow")
}

pub fn checked_div(a: i128, b: i128) -> i128 {
    a.checked_div(b).expect("math: division by zero or overflow")
}

pub fn isqrt(val: i128) -> i128 {
    if val < 0 {
        panic!("math: cannot sqrt negative value");
    }
    if val == 0 {
        return 0;
    }
    let mut x = val;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + val / x) / 2;
    }
    x
}

pub fn compute_lp_shares(
    amount_a: i128,
    amount_b: i128,
    reserve_a: i128,
    reserve_b: i128,
    total_supply: i128,
) -> i128 {
    if total_supply == 0 {
        isqrt(checked_mul(amount_a, amount_b))
    } else {
        let shares_a = checked_div(checked_mul(amount_a, total_supply), reserve_a);
        let shares_b = checked_div(checked_mul(amount_b, total_supply), reserve_b);
        shares_a.min(shares_b)
    }
}

pub fn compute_swap_output(amount_in: i128, input_reserve: i128, output_reserve: i128) -> i128 {
    let amount_in_after_fee = checked_div(checked_mul(amount_in, 997), 1000);
    let numerator = checked_mul(output_reserve, amount_in_after_fee);
    let denominator = checked_add(input_reserve, amount_in_after_fee);
    checked_div(numerator, denominator)
}

pub fn resolve_reserves(
    token_in: &Address,
    token_a: &Address,
    reserve_a: i128,
    reserve_b: i128,
) -> (i128, i128, bool) {
    if token_in == token_a {
        (reserve_a, reserve_b, true)
    } else {
        (reserve_b, reserve_a, false)
    }
}

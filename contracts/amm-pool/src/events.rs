use soroban_sdk::{symbol_short, Address, Env, Symbol};

pub fn liquidity_added(
    env: &Env,
    provider: &Address,
    amount_a: i128,
    amount_b: i128,
    shares: i128,
) {
    let topic: Symbol = symbol_short!("liq_add");
    env.events().publish(
        (topic, provider.clone()),
        (amount_a, amount_b, shares),
    );
}

pub fn liquidity_removed(
    env: &Env,
    provider: &Address,
    amount_a: i128,
    amount_b: i128,
    shares: i128,
) {
    let topic: Symbol = symbol_short!("liq_rmv");
    env.events().publish(
        (topic, provider.clone()),
        (amount_a, amount_b, shares),
    );
}

pub fn swap_executed(
    env: &Env,
    buyer: &Address,
    token_in: &Address,
    amount_in: i128,
    amount_out: i128,
) {
    let topic: Symbol = symbol_short!("swap_ex");
    env.events().publish(
        (topic, buyer.clone()),
        (token_in.clone(), amount_in, amount_out),
    );
}

use soroban_sdk::{symbol_short, Address, Env, Symbol};

const ADMIN: Symbol = symbol_short!("ADMIN");
const TOKEN_A: Symbol = symbol_short!("TKNA");
const TOKEN_B: Symbol = symbol_short!("TKNB");
const RESERVE_A: Symbol = symbol_short!("RESA");
const RESERVE_B: Symbol = symbol_short!("RESB");
const TOTAL_SUPPLY: Symbol = symbol_short!("SUPPLY");
const FEE_NUMERATOR: Symbol = symbol_short!("FEEN");
const FEE_DENOMINATOR: Symbol = symbol_short!("FEED");
const BALANCE_PREFIX: Symbol = symbol_short!("BAL");

pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&ADMIN)
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&ADMIN, admin);
}

pub fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&ADMIN).unwrap()
}

pub fn set_token_a(env: &Env, token: &Address) {
    env.storage().instance().set(&TOKEN_A, token);
}

pub fn get_token_a(env: &Env) -> Address {
    env.storage().instance().get(&TOKEN_A).unwrap()
}

pub fn set_token_b(env: &Env, token: &Address) {
    env.storage().instance().set(&TOKEN_B, token);
}

pub fn get_token_b(env: &Env) -> Address {
    env.storage().instance().get(&TOKEN_B).unwrap()
}

pub fn set_reserve_a(env: &Env, amount: i128) {
    env.storage().instance().set(&RESERVE_A, &amount);
}

pub fn get_reserve_a(env: &Env) -> i128 {
    env.storage().instance().get(&RESERVE_A).unwrap_or(0)
}

pub fn set_reserve_b(env: &Env, amount: i128) {
    env.storage().instance().set(&RESERVE_B, &amount);
}

pub fn get_reserve_b(env: &Env) -> i128 {
    env.storage().instance().get(&RESERVE_B).unwrap_or(0)
}

pub fn set_total_supply(env: &Env, amount: i128) {
    env.storage().instance().set(&TOTAL_SUPPLY, &amount);
}

pub fn get_total_supply(env: &Env) -> i128 {
    env.storage().instance().get(&TOTAL_SUPPLY).unwrap_or(0)
}

pub fn set_fee_numerator(env: &Env, amount: i128) {
    env.storage().instance().set(&FEE_NUMERATOR, &amount);
}

pub fn get_fee_numerator(env: &Env) -> i128 {
    env.storage().instance().get(&FEE_NUMERATOR).unwrap_or(997)
}

pub fn set_fee_denominator(env: &Env, amount: i128) {
    env.storage().instance().set(&FEE_DENOMINATOR, &amount);
}

pub fn get_fee_denominator(env: &Env) -> i128 {
    env.storage().instance().get(&FEE_DENOMINATOR).unwrap_or(1000)
}

fn balance_key(owner: &Address) -> (Symbol, Address) {
    (BALANCE_PREFIX, owner.clone())
}

pub fn set_lp_balance(env: &Env, owner: &Address, amount: i128) {
    let key = balance_key(owner);
    env.storage().persistent().set(&key, &amount);
}

pub fn get_lp_balance(env: &Env, owner: &Address) -> i128 {
    let key = balance_key(owner);
    env.storage().persistent().get(&key).unwrap_or(0)
}

pub fn get_reserves(env: &Env) -> (i128, i128) {
    (get_reserve_a(env), get_reserve_b(env))
}

use soroban_sdk::token::Client as TokenClient;
use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env};

use crate::errors::PoolError;
use crate::{events, math, storage};

#[contract]
pub struct AmmPool;

#[contractimpl]
impl AmmPool {
    pub fn initialize(env: Env, admin: Address, token_a: Address, token_b: Address) {
        if storage::has_admin(&env) {
            panic_with_error!(&env, PoolError::AlreadyInitialized);
        }
        if token_a == token_b {
            panic_with_error!(&env, PoolError::InvalidToken);
        }
        storage::set_admin(&env, &admin);
        storage::set_token_a(&env, &token_a);
        storage::set_token_b(&env, &token_b);
        storage::set_reserve_a(&env, 0);
        storage::set_reserve_b(&env, 0);
        storage::set_total_supply(&env, 0);
        storage::set_fee_numerator(&env, 997);
        storage::set_fee_denominator(&env, 1000);
    }

    pub fn add_liquidity(
        env: Env,
        provider: Address,
        amount_a: i128,
        amount_b: i128,
    ) -> i128 {
        provider.require_auth();

        if amount_a <= 0 || amount_b <= 0 {
            panic_with_error!(&env, PoolError::InvalidAmount);
        }

        let reserve_a = storage::get_reserve_a(&env);
        let reserve_b = storage::get_reserve_b(&env);
        let total_supply = storage::get_total_supply(&env);
        let token_a = storage::get_token_a(&env);
        let token_b = storage::get_token_b(&env);

        let shares =
            math::compute_lp_shares(amount_a, amount_b, reserve_a, reserve_b, total_supply);

        if shares <= 0 {
            panic_with_error!(&env, PoolError::InsufficientLiquidity);
        }

        let token_a_client = TokenClient::new(&env, &token_a);
        let token_b_client = TokenClient::new(&env, &token_b);
        token_a_client.transfer(&provider, &env.current_contract_address(), &amount_a);
        token_b_client.transfer(&provider, &env.current_contract_address(), &amount_b);

        storage::set_reserve_a(&env, math::checked_add(reserve_a, amount_a));
        storage::set_reserve_b(&env, math::checked_add(reserve_b, amount_b));
        storage::set_total_supply(&env, math::checked_add(total_supply, shares));

        let balance = storage::get_lp_balance(&env, &provider);
        storage::set_lp_balance(&env, &provider, math::checked_add(balance, shares));

        events::liquidity_added(&env, &provider, amount_a, amount_b, shares);

        shares
    }

    pub fn remove_liquidity(
        env: Env,
        provider: Address,
        shares: i128,
        min_amount_a: i128,
        min_amount_b: i128,
    ) -> (i128, i128) {
        provider.require_auth();

        if shares <= 0 {
            panic_with_error!(&env, PoolError::InvalidAmount);
        }

        let reserve_a = storage::get_reserve_a(&env);
        let reserve_b = storage::get_reserve_b(&env);
        let total_supply = storage::get_total_supply(&env);
        let token_a = storage::get_token_a(&env);
        let token_b = storage::get_token_b(&env);

        let amount_a = math::checked_div(math::checked_mul(reserve_a, shares), total_supply);
        let amount_b = math::checked_div(math::checked_mul(reserve_b, shares), total_supply);

        if amount_a < min_amount_a || amount_b < min_amount_b {
            panic_with_error!(&env, PoolError::SlippageExceeded);
        }
        if amount_a <= 0 || amount_b <= 0 {
            panic_with_error!(&env, PoolError::InsufficientLiquidity);
        }

        let balance = storage::get_lp_balance(&env, &provider);
        if balance < shares {
            panic_with_error!(&env, PoolError::InsufficientBalance);
        }
        storage::set_lp_balance(&env, &provider, math::checked_sub(balance, shares));

        storage::set_reserve_a(&env, math::checked_sub(reserve_a, amount_a));
        storage::set_reserve_b(&env, math::checked_sub(reserve_b, amount_b));
        storage::set_total_supply(&env, math::checked_sub(total_supply, shares));

        let token_a_client = TokenClient::new(&env, &token_a);
        let token_b_client = TokenClient::new(&env, &token_b);
        token_a_client.transfer(&env.current_contract_address(), &provider, &amount_a);
        token_b_client.transfer(&env.current_contract_address(), &provider, &amount_b);

        events::liquidity_removed(&env, &provider, amount_a, amount_b, shares);

        (amount_a, amount_b)
    }

    pub fn swap(
        env: Env,
        buyer: Address,
        token_in: Address,
        amount_in: i128,
        min_amount_out: i128,
    ) -> i128 {
        buyer.require_auth();

        if amount_in <= 0 {
            panic_with_error!(&env, PoolError::InvalidAmount);
        }

        let reserve_a = storage::get_reserve_a(&env);
        let reserve_b = storage::get_reserve_b(&env);
        let token_a = storage::get_token_a(&env);
        let token_b = storage::get_token_b(&env);

        if token_in != token_a && token_in != token_b {
            panic_with_error!(&env, PoolError::InvalidToken);
        }

        let (input_reserve, output_reserve, is_token_a) =
            math::resolve_reserves(&token_in, &token_a, reserve_a, reserve_b);

        let amount_out = math::compute_swap_output(amount_in, input_reserve, output_reserve);

        if amount_out < min_amount_out {
            panic_with_error!(&env, PoolError::SlippageExceeded);
        }
        if amount_out <= 0 {
            panic_with_error!(&env, PoolError::InsufficientOutput);
        }
        if amount_out >= output_reserve {
            panic_with_error!(&env, PoolError::InsufficientLiquidity);
        }

        let token_in_client = TokenClient::new(&env, &token_in);
        token_in_client.transfer(&buyer, &env.current_contract_address(), &amount_in);

        let token_out = if is_token_a { &token_b } else { &token_a };
        let token_out_client = TokenClient::new(&env, token_out);
        token_out_client.transfer(&env.current_contract_address(), &buyer, &amount_out);

        if is_token_a {
            storage::set_reserve_a(&env, math::checked_add(reserve_a, amount_in));
            storage::set_reserve_b(&env, math::checked_sub(reserve_b, amount_out));
        } else {
            storage::set_reserve_a(&env, math::checked_sub(reserve_a, amount_out));
            storage::set_reserve_b(&env, math::checked_add(reserve_b, amount_in));
        }

        events::swap_executed(&env, &buyer, &token_in, amount_in, amount_out);

        amount_out
    }

    pub fn get_reserves(env: Env) -> (i128, i128) {
        storage::get_reserves(&env)
    }

    pub fn get_lp_balance(env: Env, owner: Address) -> i128 {
        storage::get_lp_balance(&env, &owner)
    }

    pub fn get_total_supply(env: Env) -> i128 {
        storage::get_total_supply(&env)
    }

    pub fn get_k(env: Env) -> i128 {
        let (a, b) = storage::get_reserves(&env);
        math::checked_mul(a, b)
    }

    pub fn get_token_a(env: Env) -> Address {
        storage::get_token_a(&env)
    }

    pub fn get_token_b(env: Env) -> Address {
        storage::get_token_b(&env)
    }
}

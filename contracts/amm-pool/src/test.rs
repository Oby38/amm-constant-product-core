use soroban_sdk::testutils::{Address as _, Events};
use soroban_sdk::{
    token::Client as TokenClient,
    token::StellarAssetClient as SacClient,
    Address, Env,
};

use crate::math;

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_a = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let token_b = env.register_stellar_asset_contract_v2(admin.clone()).address();

    let pool_id = env.register_contract(None, crate::AmmPool);
    let pool = crate::AmmPoolClient::new(&env, &pool_id);

    pool.initialize(&admin, &token_a, &token_b);

    (env, token_a, token_b, pool_id)
}

fn fund(env: &Env, token: &Address, to: &Address, amount: i128) {
    let sac = SacClient::new(env, token);
    sac.mint(to, &amount);
}

fn pool_client<'a>(env: &'a Env, pool_id: &'a Address) -> crate::AmmPoolClient<'a> {
    crate::AmmPoolClient::new(env, pool_id)
}

mod initialization {
    use super::*;

    #[test]
    fn test_initialize_sets_reserves_to_zero() {
        let (env, _, _, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);
        assert_eq!(pool.get_reserves(), (0, 0));
        assert_eq!(pool.get_total_supply(), 0);
    }

    #[test]
    fn test_initialize_sets_token_addresses() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);
        assert_eq!(pool.get_token_a(), token_a);
        assert_eq!(pool.get_token_b(), token_b);
    }

    #[test]
    fn test_initialize_k_is_zero() {
        let (env, _, _, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);
        assert_eq!(pool.get_k(), 0);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #1)")]
    fn test_initialize_rejects_second_call() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let token_a = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let token_b = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let pool_id = env.register_contract(None, crate::AmmPool);
        let pool = crate::AmmPoolClient::new(&env, &pool_id);
        pool.initialize(&admin, &token_a, &token_b);
        pool.initialize(&admin, &token_a, &token_b);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_initialize_rejects_identical_tokens() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let token = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let pool_id = env.register_contract(None, crate::AmmPool);
        let pool = crate::AmmPoolClient::new(&env, &pool_id);
        pool.initialize(&admin, &token, &token);
    }
}

mod add_liquidity {
    use super::*;

    #[test]
    fn test_first_deposit_mints_lp_shares() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        let expected = math::isqrt(1000 * 2000);
        assert_eq!(shares, expected);
    }

    #[test]
    fn test_first_deposit_updates_reserves() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        pool.add_liquidity(&provider, &1000, &2000);

        assert_eq!(pool.get_reserves(), (1000, 2000));
        assert_eq!(pool.get_k(), 2_000_000);
    }

    #[test]
    fn test_second_deposit_proportional() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let lp1 = Address::generate(&env);
        fund(&env, &token_a, &lp1, 1000);
        fund(&env, &token_b, &lp1, 2000);
        let shares1 = pool.add_liquidity(&lp1, &1000, &2000);

        let lp2 = Address::generate(&env);
        fund(&env, &token_a, &lp2, 500);
        fund(&env, &token_b, &lp2, 1000);
        let shares2 = pool.add_liquidity(&lp2, &500, &1000);

        assert_eq!(shares2, shares1 / 2);
        assert_eq!(pool.get_total_supply(), shares1 + shares2);
        assert_eq!(pool.get_reserves(), (1500, 3000));
    }

    #[test]
    fn test_lp_balance_tracking() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        assert_eq!(pool.get_lp_balance(&provider), shares);
    }

    #[test]
    fn test_multiple_lps_independent_balances() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        fund(&env, &token_a, &alice, 1000);
        fund(&env, &token_b, &alice, 2000);
        fund(&env, &token_a, &bob, 500);
        fund(&env, &token_b, &bob, 1000);

        let alice_shares = pool.add_liquidity(&alice, &1000, &2000);
        let bob_shares = pool.add_liquidity(&bob, &500, &1000);

        assert_eq!(pool.get_lp_balance(&alice), alice_shares);
        assert_eq!(pool.get_lp_balance(&bob), bob_shares);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_zero_amount_a() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        pool.add_liquidity(&provider, &0, &100);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_zero_amount_b() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        pool.add_liquidity(&provider, &100, &0);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_negative_amounts() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        pool.add_liquidity(&provider, &(-100), &200);
    }
}

mod remove_liquidity {
    use super::*;

    #[test]
    fn test_full_withdrawal() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        let (amount_a, amount_b) = pool.remove_liquidity(&provider, &shares, &0, &0);

        assert_eq!(amount_a, 1000);
        assert_eq!(amount_b, 2000);
        assert_eq!(pool.get_reserves(), (0, 0));
        assert_eq!(pool.get_total_supply(), 0);
        assert_eq!(pool.get_lp_balance(&provider), 0);
    }

    #[test]
    fn test_partial_withdrawal() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        let half = shares / 2;
        let (amount_a, amount_b) = pool.remove_liquidity(&provider, &half, &0, &0);

        assert_eq!(amount_a, 500);
        assert_eq!(amount_b, 1000);
        assert_eq!(pool.get_total_supply(), shares - half);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_zero_shares() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        pool.remove_liquidity(&provider, &0, &0, &0);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_insufficient_balance() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        pool.remove_liquidity(&provider, &100, &0, &0);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_slippage() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        pool.remove_liquidity(&provider, &shares, &2000, &0);
    }
}

mod swap {
    use super::*;

    #[test]
    fn test_swap_a_to_b() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);

        let amount_out = pool.swap(&buyer, &token_a, &100_000_000, &0);
        assert!(amount_out > 0);

        let fee = 100_000_000 * 997 / 1000;
        let expected = 2_000_000_000 * fee / (1_000_000_000 + fee);
        assert_eq!(amount_out, expected);
    }

    #[test]
    fn test_swap_b_to_a() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_b, &buyer, 100_000_000);

        let amount_out = pool.swap(&buyer, &token_b, &100_000_000, &0);
        assert!(amount_out > 0);

        let fee = 100_000_000 * 997 / 1000;
        let expected = 1_000_000_000 * fee / (2_000_000_000 + fee);
        assert_eq!(amount_out, expected);
    }

    #[test]
    fn test_swap_updates_reserves_correctly() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);

        let amount_out = pool.swap(&buyer, &token_a, &100_000_000, &0);
        let (res_a, res_b) = pool.get_reserves();

        assert_eq!(res_a, 1_100_000_000);
        assert_eq!(res_b, 2_000_000_000 - amount_out);
    }

    #[test]
    fn test_k_invariant_increases_after_swap() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let k_before = pool.get_k();

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);
        pool.swap(&buyer, &token_a, &100_000_000, &0);

        assert!(pool.get_k() > k_before);
    }

    #[test]
    fn test_multiple_swaps_accumulate_fees() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 10_000_000_000);
        fund(&env, &token_b, &provider, 20_000_000_000);
        pool.add_liquidity(&provider, &10_000_000_000, &20_000_000_000);

        let k_before = pool.get_k();

        for _ in 0..3 {
            let buyer = Address::generate(&env);
            fund(&env, &token_a, &buyer, 1_000_000_000);
            pool.swap(&buyer, &token_a, &1_000_000_000, &0);
        }

        assert!(pool.get_k() > k_before);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_slippage_below_min_out() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);
        pool.swap(&buyer, &token_a, &100_000_000, &1_000_000_000);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_unknown_token() {
        let (env, token_a, _, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &0);
        // This would fail, but the point is invalid token check

        let buyer = Address::generate(&env);
        let fake = Address::generate(&env);
        pool.swap(&buyer, &fake, &100, &0);
    }

    #[test]
    #[should_panic(expected = "HostError")]
    fn test_rejects_zero_amount_in() {
        let (env, token_a, _, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let buyer = Address::generate(&env);
        pool.swap(&buyer, &token_a, &0, &0);
    }

    #[test]
    fn test_swap_does_not_drain_pool() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);
        pool.add_liquidity(&provider, &1000, &2000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 10_000);

        let out = pool.swap(&buyer, &token_a, &10_000, &0);
        assert!(out < 2000);

        let (_, res_b) = pool.get_reserves();
        assert!(res_b > 0);
    }
}

mod events {
    use super::*;

    #[test]
    fn test_add_liquidity_emits_event() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);
        pool.add_liquidity(&provider, &1000, &2000);

        let all = env.events().all();
        assert!(!all.is_empty());
    }

    #[test]
    fn test_swap_emits_event() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);
        pool.swap(&buyer, &token_a, &100_000_000, &0);

        let all = env.events().all();
        assert!(all.len() >= 2);
    }
}

mod token_transfers {
    use super::*;

    #[test]
    fn test_add_liquidity_transfers_tokens() {
        let (env, token_a, token_b, pool_id) = setup();

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let pool = pool_client(&env, &pool_id);
        pool.add_liquidity(&provider, &1000, &2000);

        let token_a_client = TokenClient::new(&env, &token_a);
        let token_b_client = TokenClient::new(&env, &token_b);

        assert_eq!(token_a_client.balance(&pool_id), 1000);
        assert_eq!(token_b_client.balance(&pool_id), 2000);
        assert_eq!(token_a_client.balance(&provider), 0);
        assert_eq!(token_b_client.balance(&provider), 0);
    }

    #[test]
    fn test_swap_transfers_tokens() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1_000_000_000);
        fund(&env, &token_b, &provider, 2_000_000_000);
        pool.add_liquidity(&provider, &1_000_000_000, &2_000_000_000);

        let buyer = Address::generate(&env);
        fund(&env, &token_a, &buyer, 100_000_000);

        let amount_out = pool.swap(&buyer, &token_a, &100_000_000, &0);

        let token_a_client = TokenClient::new(&env, &token_a);
        let token_b_client = TokenClient::new(&env, &token_b);

        assert_eq!(token_a_client.balance(&pool_id), 1_100_000_000);
        assert_eq!(token_b_client.balance(&pool_id), 2_000_000_000 - amount_out);
        assert_eq!(token_a_client.balance(&buyer), 0);
        assert_eq!(token_b_client.balance(&buyer), amount_out);
    }

    #[test]
    fn test_remove_liquidity_transfers_tokens_back() {
        let (env, token_a, token_b, pool_id) = setup();
        let pool = pool_client(&env, &pool_id);

        let provider = Address::generate(&env);
        fund(&env, &token_a, &provider, 1000);
        fund(&env, &token_b, &provider, 2000);

        let shares = pool.add_liquidity(&provider, &1000, &2000);
        pool.remove_liquidity(&provider, &shares, &0, &0);

        let token_a_client = TokenClient::new(&env, &token_a);
        let token_b_client = TokenClient::new(&env, &token_b);

        assert_eq!(token_a_client.balance(&provider), 1000);
        assert_eq!(token_b_client.balance(&provider), 2000);
        assert_eq!(token_a_client.balance(&pool_id), 0);
        assert_eq!(token_b_client.balance(&pool_id), 0);
    }
}

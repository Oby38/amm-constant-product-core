// Integration tests that exercise the full deploy → initialize → add_liquidity → swap pipeline.
// These run against a fresh Soroban environment per test (no real network dependency).

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{
    token::Client as TokenClient,
    token::StellarAssetClient as SacClient,
    Address, Env,
};

fn deploy_full_pipeline() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_a = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let token_b = env.register_stellar_asset_contract_v2(admin.clone()).address();

    let pool_id = env.register_contract(None, amm_pool::AmmPool);
    let pool = amm_pool::AmmPoolClient::new(&env, &pool_id);
    pool.initialize(&admin, &token_a, &token_b);

    (env, admin, token_a, token_b, pool_id)
}

#[test]
fn full_pipeline_happy_path() {
    let (env, _admin, token_a, token_b, pool_id) = deploy_full_pipeline();
    let pool = amm_pool::AmmPoolClient::new(&env, &pool_id);

    let alice = Address::generate(&env);
    let bob = Address::generate(&env);

    // Fund Alice
    let sac_a = SacClient::new(&env, &token_a);
    let sac_b = SacClient::new(&env, &token_b);
    sac_a.mint(&alice, &1_000_000_000);
    sac_b.mint(&alice, &2_000_000_000);

    // Alice adds liquidity
    let shares = pool.add_liquidity(&alice, &1_000_000_000, &2_000_000_000);
    assert!(shares > 0);
    assert_eq!(pool.get_reserves(), (1_000_000_000, 2_000_000_000));
    assert_eq!(pool.get_total_supply(), shares);
    assert_eq!(pool.get_lp_balance(&alice), shares);

    // Fund Bob
    sac_a.mint(&bob, &100_000_000);

    // Bob swaps A → B
    let out = pool.swap(&bob, &token_a, &100_000_000, &0);
    assert!(out > 0);

    // Verify Bob received output tokens
    let token_b_client = TokenClient::new(&env, &token_b);
    assert_eq!(token_b_client.balance(&bob), out);

    // Pool k increased due to fees
    let (res_a, res_b) = pool.get_reserves();
    assert!(res_a > 1_000_000_000);
    assert!(res_b < 2_000_000_000);
    assert!(pool.get_k() > 2_000_000_000_000_000_000);

    // Alice removes half her liquidity
    let half = shares / 2;
    let (amount_a, amount_b) = pool.remove_liquidity(&alice, &half, &0, &0);
    assert!(amount_a > 0);
    assert!(amount_b > 0);

    let final_supply = pool.get_total_supply();
    assert_eq!(final_supply, shares - half);
}

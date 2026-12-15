//! Requirement tests for UC-01 "Set protocol limits", UC-02 "Create an agent
//! with a mandate" and UC-03 "Fund the risk budget" (REQ-01 to REQ-10).
//!
//! TRP-012 (Sprint 1): written *before* IX-01 to IX-03 exist (TRP-013 to
//! TRP-015, Sprint 2). Every test asserts the *final* behaviour the
//! requirement describes, so each one is expected to fail right now ("red"),
//! for one of two reasons:
//!   - a direct assertion fails (the handler is a stub that always returns
//!     `NotImplemented`, so nothing it claims to do actually happened), or
//!   - a Given-step panics while setting up a *later* instruction's test,
//!     because an *earlier* instruction it depends on is also a stub.
//!
//! As each instruction is implemented, the tests whose dependencies are now
//! satisfied turn green, in the order IX-01, IX-02, IX-03.
//!
//! Run with:
//!   anchor build   # or: cargo build-sbf --manifest-path programs/trapot/Cargo.toml
//!   cargo test -p trapot-tests

use trapot::error::TrapotError;
use trapot::state::AgentStatus;
use trapot_tests::*;

/// REQ-01 (UC-01): initializing stores the settings.
///
/// Given no settings exist, when the admin initializes with a USDC mint, an
/// allowed swap program and a funds ceiling, then those values are recorded
/// and the total funded is 0.
#[test]
fn req_01_initialize_records_the_protocol_settings() {
    let mut env = TestEnv::new();

    env.init_protocol(10_000 * USDC);

    let config = env.config().expect("the config account should now exist");
    assert_eq!(config.admin, env.admin.pubkey());
    assert_eq!(config.quote_mint, env.usdc_mint);
    assert_eq!(config.swap_program, SWAP_PROGRAM_STAND_IN);
    assert_eq!(config.funds_ceiling, 10_000 * USDC);
    assert_eq!(config.total_funded, 0);
}

/// REQ-02 (UC-01): initializing twice is refused.
///
/// Given initialized settings, when anyone initializes again with different
/// values, then the call is refused and the settings are unchanged.
#[test]
fn req_02_refuses_to_initialize_twice() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC);

    let ix = trapot_tests::ix::initialize_protocol(
        &env.admin.pubkey(),
        &env.usdc_mint,
        &SWAP_PROGRAM_STAND_IN,
        999 * USDC,
    );
    let admin = env.admin.insecure_clone();
    let result = env.send(ix, &[&admin]);

    // The System program refuses to initialize an account that already
    // exists; there is no Trapot error code for that, so only "it failed" is
    // checked here (see the note on `expect_failed`).
    expect_failed(result);
    let config = env
        .config()
        .expect("the original settings must still exist");
    assert_eq!(
        config.funds_ceiling,
        10_000 * USDC,
        "settings must be unchanged"
    );
}

/// REQ-03 (UC-02): creating an agent stores the trader's mandate.
///
/// Given an initialized protocol, when trader T creates an agent with a
/// mandate, then the agent stores that mandate, with 0 USDC funded and a net
/// realized result of 0.
#[test]
fn req_03_create_agent_stores_the_mandate() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01

    env.create_default_agent(1); // depends on IX-02; panics (red) until it exists

    let trader_pubkey = env.trader.pubkey();
    let agent = env
        .agent(&trader_pubkey, 1)
        .expect("the agent account should now exist");
    assert_eq!(agent.trader, trader_pubkey);
    assert_eq!(agent.agent_id, 1);
    assert_eq!(agent.mandate, env.default_mandate());
    assert_eq!(agent.funded, 0);
    assert_eq!(agent.withdrawn, 0);
    assert_eq!(agent.realized_result, 0);
}

/// REQ-04 (UC-02): a zero maximum loss is refused.
///
/// Given an initialized protocol, when a trader creates an agent with
/// maximum loss 0, then the call is refused and no agent exists.
#[test]
fn req_04_refuses_zero_max_loss() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01

    let mut mandate = env.default_mandate();
    mandate.max_loss = 0;
    let ix = trapot_tests::ix::create_agent(&env.trader.pubkey(), &env.usdc_mint, 1, mandate);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::InvalidMaxLoss);
    assert!(
        env.agent(&env.trader.pubkey(), 1).is_none(),
        "no agent should exist"
    );
}

/// REQ-05 (UC-02): an expiry that is not in the future is refused.
///
/// Given the current time is now, when a trader creates an agent with an
/// expiry equal to now, then the call is refused and no agent exists.
#[test]
fn req_05_refuses_expiry_not_in_future() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01

    let mut mandate = env.default_mandate();
    mandate.expires_at = env.now(); // not strictly in the future
    let ix = trapot_tests::ix::create_agent(&env.trader.pubkey(), &env.usdc_mint, 1, mandate);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::ExpiryNotInFuture);
    assert!(
        env.agent(&env.trader.pubkey(), 1).is_none(),
        "no agent should exist"
    );
}

/// REQ-06 (UC-03): funding moves USDC into the agent's balance.
///
/// Given an Active agent with 0 USDC and a trader holding 1,000 USDC, when
/// the trader funds 1,000, then the agent's balance is 1,000 and the
/// trader's is 0.
#[test]
fn req_06_funding_moves_usdc_into_the_agents_balance() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01
    env.create_default_agent(1); // depends on IX-02
    let trader_pubkey = env.trader.pubkey();
    let trader_usdc = env.give_usdc(&trader_pubkey, 1_000 * USDC);

    let ix = trapot_tests::ix::fund_agent(
        &trader_pubkey,
        &trader_pubkey,
        1,
        &env.usdc_mint,
        1_000 * USDC,
    );
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "fund_agent");
    let vault = trapot_tests::ix::agent_usdc_vault(
        &trapot_tests::ix::agent_pda(&trader_pubkey, 1),
        &env.usdc_mint,
    );
    assert_eq!(env.token_balance(&vault), 1_000 * USDC);
    assert_eq!(env.token_balance(&trader_usdc), 0);
}

/// REQ-07 (UC-03, UC-01): funding raises the protocol's total funded.
///
/// Given a total funded of 0, when an agent is funded with 1,000 USDC, then
/// the total funded is 1,000.
#[test]
fn req_07_funding_raises_total_funded() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01
    env.create_default_agent(1); // depends on IX-02
    assert_eq!(env.config().unwrap().total_funded, 0);
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 1_000 * USDC);

    let ix = trapot_tests::ix::fund_agent(
        &trader_pubkey,
        &trader_pubkey,
        1,
        &env.usdc_mint,
        1_000 * USDC,
    );
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "fund_agent");
    assert_eq!(env.config().unwrap().total_funded, 1_000 * USDC);
}

/// REQ-08 (UC-03): only the agent's own trader may fund it.
///
/// Given an agent of trader A, when trader B tries to fund it, then the
/// funding is refused and no balance changes.
#[test]
fn req_08_only_the_agents_trader_may_fund_it() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01
    env.create_default_agent(1); // depends on IX-02
    let trader_a = env.trader.pubkey();
    let trader_b = env.stranger.insecure_clone();
    let stranger_usdc = env.give_usdc(&trader_b.pubkey(), 1_000 * USDC);

    let ix =
        trapot_tests::ix::fund_agent(&trader_b.pubkey(), &trader_a, 1, &env.usdc_mint, 100 * USDC);
    let result = env.send(ix, &[&trader_b]);

    expect_refused(result, TrapotError::NotAgentTrader);
    assert_eq!(
        env.token_balance(&stranger_usdc),
        1_000 * USDC,
        "nothing should have moved"
    );
}

/// REQ-09 (UC-03, UC-07): a non-Active agent cannot be funded.
///
/// Given a Halted agent, when its trader funds 100 USDC, then the funding is
/// refused and no balance changes.
///
/// The agent is forced into the Halted status directly (see
/// `TestEnv::force_agent_status`), because IX-05's automatic halt (UC-07)
/// does not exist yet. This test only needs *some* Halted agent to exist,
/// not a halt reached through trading.
#[test]
fn req_09_refuses_to_fund_a_non_active_agent() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01
    env.create_default_agent(1); // depends on IX-02
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 1_000 * USDC);
    env.force_agent_status(&trader_pubkey, 1, AgentStatus::Halted);

    let ix = trapot_tests::ix::fund_agent(
        &trader_pubkey,
        &trader_pubkey,
        1,
        &env.usdc_mint,
        100 * USDC,
    );
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::AgentNotActive);
}

/// REQ-10 (UC-03, UC-01): funding cannot push the total above the ceiling.
///
/// Given a ceiling of 10,000 and a total funded of 9,500, when a trader
/// funds 600 USDC, then the funding is refused and no balance changes.
///
/// The total funded is set directly with `force_total_funded` so the test
/// does not depend on nine other successful fundings to reach 9,500.
#[test]
fn req_10_refuses_funding_that_would_exceed_the_ceiling() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // depends on IX-01
    env.create_default_agent(1); // depends on IX-02
    let trader_pubkey = env.trader.pubkey();
    let trader_usdc = env.give_usdc(&trader_pubkey, 600 * USDC);
    env.force_total_funded(9_500 * USDC);

    let ix = trapot_tests::ix::fund_agent(
        &trader_pubkey,
        &trader_pubkey,
        1,
        &env.usdc_mint,
        600 * USDC,
    );
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::ExceedsFundsCeiling);
    assert_eq!(
        env.token_balance(&trader_usdc),
        600 * USDC,
        "nothing should have moved"
    );
}

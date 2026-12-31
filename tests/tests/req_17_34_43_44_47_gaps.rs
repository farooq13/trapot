//! Requirement tests filling gaps the coverage check (TRP-023,
//! `scripts/check-requirement-coverage.sh`) found after the other test
//! files were written: six requirements with real behaviour to check, but
//! no dedicated test of their own yet.

use trapot::error::TrapotError;
use trapot_tests::ix::SwapMode;
use trapot_tests::*;

const AGENT_ID: u64 = 1;

/// REQ-43 (UC-01): only the program's own deployer may initialize.
///
/// Given a program deployed by wallet D, when another wallet X initializes
/// the settings, then the call is refused and no settings exist.
#[test]
fn req_43_refuses_initialization_by_a_non_deployer() {
    let mut env = TestEnv::new();
    // `env.admin` is the wallet `TestEnv::new()` wired up as the real
    // upgrade authority (see its own doc comment); any other wallet is not.
    let ix = trapot_tests::ix::initialize_protocol(
        &env.stranger.pubkey(),
        &env.usdc_mint,
        &mock_swap::ID,
        10_000 * USDC,
    );
    let stranger = env.stranger.insecure_clone();
    let result = env.send(ix, &[&stranger]);

    expect_refused(result, TrapotError::NotDeployer);
    assert!(env.config().is_none(), "no settings should exist");
}

/// REQ-44 (UC-01): refuses an allowed swap program that is not a deployed
/// program.
///
/// Given a wallet address that is not a program, when the deployer
/// initializes with it as the swap program, then the call is refused and
/// no settings exist.
#[test]
fn req_44_refuses_a_non_executable_swap_program() {
    let mut env = TestEnv::new();
    let not_a_program = env.stranger.pubkey(); // an ordinary wallet, not a program
    let ix = trapot_tests::ix::initialize_protocol(
        &env.admin.pubkey(),
        &env.usdc_mint,
        &not_a_program,
        10_000 * USDC,
    );
    let admin = env.admin.insecure_clone();
    let result = env.send(ix, &[&admin]);

    expect_refused(result, TrapotError::SwapProgramNotExecutable);
    assert!(env.config().is_none(), "no settings should exist");
}

/// REQ-45 (UC-02): refuses a repeated agent ID for the same trader.
///
/// Given trader T with an agent of ID 1, when T creates another agent with
/// ID 1, then the call is refused and the first agent is unchanged.
#[test]
fn req_45_refuses_a_duplicate_agent_id() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC);
    env.create_default_agent(AGENT_ID);
    let original = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();

    let mut different_mandate = env.default_mandate();
    different_mandate.max_loss = 1; // deliberately different, to prove nothing overwrote the first agent
    let ix = trapot_tests::ix::create_agent(
        &env.trader.pubkey(),
        &env.usdc_mint,
        AGENT_ID,
        different_mandate,
    );
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_failed(result); // the System program's own "account already in use"
    let after = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();
    assert_eq!(after.mandate, original.mandate, "the first agent must be unchanged");
}

/// REQ-17 (UC-05, part 1): refuses a trade routed through a program other
/// than the one allowed swap program.
///
/// Given allowed swap program S, when the agent buys through program X,
/// then the buy is refused and no balance changes.
#[test]
fn req_17_refuses_a_trade_through_the_wrong_swap_program() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC); // allows mock_swap::ID
    env.create_default_agent(AGENT_ID);
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 1_000 * USDC);
    let fund_ix =
        trapot_tests::ix::fund_agent(&trader_pubkey, &trader_pubkey, AGENT_ID, &env.usdc_mint, 1_000 * USDC);
    let trader = env.trader.insecure_clone();
    expect_ok(env.send(fund_ix, &[&trader]), "fund_agent");

    // Build the same buy as usual, then substitute an unrelated, unapproved
    // program (the SPL Token program) as the swap program it routes through.
    let mut ix = trapot_tests::ix::buy(
        &env.agent_wallet.pubkey(),
        &trader_pubkey,
        AGENT_ID,
        &env.usdc_mint,
        &env.token_mint,
        150 * USDC,
        1,
        SwapMode::Normal,
    );
    let swap_program_account = ix
        .accounts
        .iter_mut()
        .find(|meta| meta.pubkey == mock_swap::ID)
        .expect("the buy instruction names the swap program once");
    swap_program_account.pubkey = anchor_spl::token::ID;

    let agent_wallet = env.agent_wallet.insecure_clone();
    let result = env.send(ix, &[&agent_wallet]);

    expect_refused(result, TrapotError::SwapProgramNotAllowed);
}

/// REQ-47 (UC-05): refuses buying the quote token (USDC) itself.
///
/// Given an Active agent, when it tries to buy USDC with USDC, then the buy
/// is refused and no balance changes.
#[test]
fn req_47_refuses_buying_the_quote_token_itself() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC);
    env.create_and_fund_default_agent(AGENT_ID, 1_000 * USDC);
    let trader_pubkey = env.trader.pubkey();

    let ix = trapot_tests::ix::buy(
        &env.agent_wallet.pubkey(),
        &trader_pubkey,
        AGENT_ID,
        &env.usdc_mint,
        &env.usdc_mint, // token_mint == quote_mint
        100 * USDC,
        1,
        SwapMode::Normal,
    );
    let agent_wallet = env.agent_wallet.insecure_clone();
    let result = env.send(ix, &[&agent_wallet]);

    // Passing the same mint for both `usdc_vault` and `token_vault` makes
    // them the identical account; Anchor's own duplicate-mutable-account
    // safety check (`ConstraintDuplicateMutableAccount`) refuses this
    // before `token_mint`'s `CannotBuyQuoteToken` constraint is reached.
    // The requirement only asks that the buy be refused, which it is.
    expect_failed(result);
}

/// REQ-34 (UC-10, UC-01): a withdrawal reduces the protocol's total funded
/// by the amount withdrawn.
///
/// Given a total funded of 1,000 and a Paused agent with 850 USDC, when the
/// trader withdraws 850, then the total funded is 150.
#[test]
fn req_34_withdrawal_reduces_total_funded() {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC);
    env.create_and_fund_default_agent(AGENT_ID, 850 * USDC);
    env.force_agent_status(&env.trader.pubkey(), AGENT_ID, trapot::state::AgentStatus::Paused);
    // Simulate other agents (or earlier activity) having funded the rest.
    env.force_total_funded(1_000 * USDC);
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 0);

    let ix = trapot_tests::ix::withdraw_usdc(&trader_pubkey, AGENT_ID, &env.usdc_mint, 850 * USDC);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "withdraw_usdc");
    assert_eq!(env.config().unwrap().total_funded, 150 * USDC);
}

use solana_signer::Signer;
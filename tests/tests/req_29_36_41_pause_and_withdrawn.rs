//! Requirement tests for UC-09 "Pause the agent" and UC-10 "Withdraw
//! remaining funds": `pause_agent` (IX-06) and `withdraw_usdc` (IX-07).

use trapot::error::TrapotError;
use trapot::state::AgentStatus;
use trapot_tests::*;

const AGENT_ID: u64 = 1;

fn env_with_funded_agent(usdc_funded: u64) -> TestEnv {
    let mut env = TestEnv::new();
    env.init_protocol(10_000 * USDC);
    env.create_and_fund_default_agent(AGENT_ID, usdc_funded);
    env
}

// --- IX-06 pause_agent --------------------------------------------------

/// REQ-29 (UC-09): the trader pausing an Active agent sets it to Paused.
#[test]
fn req_29_the_trader_can_pause_an_active_agent() {
    let mut env = env_with_funded_agent(1_000 * USDC);

    let ix = trapot_tests::ix::pause_agent(&env.trader.pubkey(), &env.trader.pubkey(), AGENT_ID);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "pause_agent (trader)");
    let agent = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();
    assert_eq!(agent.status, AgentStatus::Paused);
}

/// REQ-30 (UC-09): the guardian pausing an Active agent sets it to Paused.
#[test]
fn req_30_the_guardian_can_pause_an_active_agent() {
    let mut env = env_with_funded_agent(1_000 * USDC);

    let ix = trapot_tests::ix::pause_agent(&env.guardian.pubkey(), &env.trader.pubkey(), AGENT_ID);
    let guardian = env.guardian.insecure_clone();
    let result = env.send(ix, &[&guardian]);

    expect_ok(result, "pause_agent (guardian)");
    let agent = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();
    assert_eq!(agent.status, AgentStatus::Paused);
}

/// REQ-31 (UC-09): only an authorized pauser (the trader or the guardian)
/// may pause the agent.
///
/// Given an Active agent, when its agent wallet tries to pause it, then the
/// pause is refused and the status is unchanged.
#[test]
fn req_31_only_the_trader_or_guardian_may_pause() {
    let mut env = env_with_funded_agent(1_000 * USDC);

    let ix = trapot_tests::ix::pause_agent(&env.agent_wallet.pubkey(), &env.trader.pubkey(), AGENT_ID);
    let agent_wallet = env.agent_wallet.insecure_clone();
    let result = env.send(ix, &[&agent_wallet]);

    expect_refused(result, TrapotError::NotTraderOrGuardian);
    let agent = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();
    assert_eq!(agent.status, AgentStatus::Active);
}

/// REQ-32 (UC-09, UC-07): a non-Active agent cannot be paused again.
///
/// Given a Halted agent, when its trader pauses it, then the pause is
/// refused and the status stays Halted.
#[test]
fn req_32_refuses_to_pause_a_non_active_agent() {
    let mut env = env_with_funded_agent(1_000 * USDC);
    env.force_agent_status(&env.trader.pubkey(), AGENT_ID, AgentStatus::Halted);

    let ix = trapot_tests::ix::pause_agent(&env.trader.pubkey(), &env.trader.pubkey(), AGENT_ID);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::AgentNotActive);
    let agent = env.agent(&env.trader.pubkey(), AGENT_ID).unwrap();
    assert_eq!(agent.status, AgentStatus::Halted);
}

// --- IX-07 withdraw_usdc -------------------------------------------------

/// REQ-33 (UC-10): a withdrawal moves the stated USDC to the trader.
///
/// Given a Paused agent with 850 USDC, when the trader withdraws 850, then
/// the agent's balance is 0 and the trader receives 850.
#[test]
fn req_33_withdrawal_moves_usdc_to_the_trader() {
    let mut env = env_with_funded_agent(850 * USDC);
    env.force_agent_status(&env.trader.pubkey(), AGENT_ID, AgentStatus::Paused);
    let trader_pubkey = env.trader.pubkey();
    let trader_usdc = trapot_tests::ix::agent_token_vault(&trader_pubkey, &env.usdc_mint);
    // Ensure the trader has a USDC account to receive into (0 balance).
    env.give_usdc(&trader_pubkey, 0);

    let ix = trapot_tests::ix::withdraw_usdc(&trader_pubkey, AGENT_ID, &env.usdc_mint, 850 * USDC);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "withdraw_usdc");
    let agent = trapot_tests::ix::agent_pda(&trader_pubkey, AGENT_ID);
    let usdc_vault = trapot_tests::ix::agent_token_vault(&agent, &env.usdc_mint);
    assert_eq!(env.token_balance(&usdc_vault), 0);
    assert_eq!(env.token_balance(&trader_usdc), 850 * USDC);
}

/// REQ-41 (UC-10, UC-01): a withdrawal exceeding the total funded sets it
/// to zero.
///
/// Given a total funded of 100 and a Paused agent holding 150 USDC after
/// gains, when the trader withdraws 150, then the total funded is 0.
#[test]
fn req_41_a_withdrawal_above_total_funded_floors_it_at_zero() {
    let mut env = env_with_funded_agent(150 * USDC);
    env.force_agent_status(&env.trader.pubkey(), AGENT_ID, AgentStatus::Paused);
    env.force_total_funded(100 * USDC); // simulates 100 funded, 50 of it trading gains
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 0);

    let ix = trapot_tests::ix::withdraw_usdc(&trader_pubkey, AGENT_ID, &env.usdc_mint, 150 * USDC);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_ok(result, "withdraw_usdc");
    assert_eq!(env.config().unwrap().total_funded, 0);
}

/// REQ-35 (UC-10): only the agent's own trader may withdraw.
///
/// Given an agent of trader A, when trader B tries to withdraw, then the
/// withdrawal is refused and no balance changes. Built directly from
/// Trapot's generated accounts struct (rather than the `ix::withdraw_usdc`
/// helper, which assumes one wallet is both the signer and the agent's
/// recorded trader) so the two can legitimately differ here.
#[test]
fn req_35_only_the_agents_trader_may_withdraw() {
    use anchor_lang::{InstructionData, ToAccountMetas};

    let mut env = env_with_funded_agent(850 * USDC);
    env.force_agent_status(&env.trader.pubkey(), AGENT_ID, AgentStatus::Paused);
    let trader_a = env.trader.pubkey();
    let stranger_pubkey = env.stranger.pubkey();
    let stranger_usdc = env.give_usdc(&stranger_pubkey, 0);
    let agent = trapot_tests::ix::agent_pda(&trader_a, AGENT_ID);

    let instruction = solana_instruction::Instruction {
        program_id: trapot_tests::ix::program_id(),
        accounts: trapot::accounts::WithdrawUsdc {
            trader: stranger_pubkey,
            config: trapot_tests::ix::config_pda(),
            agent,
            usdc_vault: trapot_tests::ix::agent_token_vault(&agent, &env.usdc_mint),
            trader_usdc: stranger_usdc,
            token_program: anchor_spl::token::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::WithdrawUsdc { amount: 100 * USDC }.data(),
    };
    let stranger = env.stranger.insecure_clone();
    let result = env.send(instruction, &[&stranger]);

    expect_refused(result, TrapotError::NotAgentTrader);
}

/// REQ-36 (UC-10): withdrawal is refused while the agent is Active.
///
/// Given an Active agent with 850 USDC, when the trader withdraws 100 USDC,
/// then the withdrawal is refused and no balance changes.
#[test]
fn req_36_refuses_withdrawal_while_active() {
    let mut env = env_with_funded_agent(850 * USDC);
    let trader_pubkey = env.trader.pubkey();
    env.give_usdc(&trader_pubkey, 0);

    let ix = trapot_tests::ix::withdraw_usdc(&trader_pubkey, AGENT_ID, &env.usdc_mint, 100 * USDC);
    let trader = env.trader.insecure_clone();
    let result = env.send(ix, &[&trader]);

    expect_refused(result, TrapotError::AgentStillActive);
}

use solana_signer::Signer;
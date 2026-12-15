//! Instruction builders.
//!
//! Each builder mirrors one instruction card from the specification. They take
//! plain wallet addresses and return a ready-to-send `Instruction`, so a test
//! reads like the Given / When / Then in the requirement.

use anchor_lang::{InstructionData, ToAccountMetas};
use anchor_spl::associated_token::{self, get_associated_token_address};
use solana_address::Address;
use solana_instruction::Instruction;
use trapot::constants::{AGENT_SEED, CONFIG_SEED};
use trapot::state::Mandate;

/// The Trapot program id.
pub fn program_id() -> Address {
    trapot::ID
}

/// PDA of the protocol settings: `["config"]`.
pub fn config_pda() -> Address {
    Address::find_program_address(&[CONFIG_SEED], &trapot::ID).0
}

/// PDA of an agent: `["agent", trader, agent_id (u64, little-endian)]`.
pub fn agent_pda(trader: &Address, agent_id: u64) -> Address {
    Address::find_program_address(
        &[AGENT_SEED, trader.as_ref(), &agent_id.to_le_bytes()],
        &trapot::ID,
    )
    .0
}

/// The agent's USDC balance: the associated token account of the agent PDA.
pub fn agent_usdc_vault(agent: &Address, usdc_mint: &Address) -> Address {
    get_associated_token_address(agent, usdc_mint)
}

/// IX-01 `initialize_protocol`.
pub fn initialize_protocol(
    admin: &Address,
    usdc_mint: &Address,
    swap_program: &Address,
    funds_ceiling: u64,
) -> Instruction {
    Instruction {
        program_id: trapot::ID,
        accounts: trapot::accounts::InitializeProtocol {
            admin: *admin,
            config: config_pda(),
            quote_mint: *usdc_mint,
            swap_program: *swap_program,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::InitializeProtocol { funds_ceiling }.data(),
    }
}

/// IX-02 `create_agent`.
pub fn create_agent(
    trader: &Address,
    usdc_mint: &Address,
    agent_id: u64,
    mandate: Mandate,
) -> Instruction {
    let agent = agent_pda(trader, agent_id);
    Instruction {
        program_id: trapot::ID,
        accounts: trapot::accounts::CreateAgent {
            trader: *trader,
            config: config_pda(),
            agent,
            quote_mint: *usdc_mint,
            usdc_vault: agent_usdc_vault(&agent, usdc_mint),
            token_program: anchor_spl::token::ID,
            associated_token_program: associated_token::ID,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::CreateAgent { agent_id, mandate }.data(),
    }
}

/// IX-03 `fund_agent`. `agent_owner` is the trader the agent belongs to,
/// `signer` is who signs (normally the same wallet).
pub fn fund_agent(
    signer: &Address,
    agent_owner: &Address,
    agent_id: u64,
    usdc_mint: &Address,
    amount: u64,
) -> Instruction {
    let agent = agent_pda(agent_owner, agent_id);
    Instruction {
        program_id: trapot::ID,
        accounts: trapot::accounts::FundAgent {
            trader: *signer,
            config: config_pda(),
            agent,
            trader_usdc: get_associated_token_address(signer, usdc_mint),
            usdc_vault: agent_usdc_vault(&agent, usdc_mint),
            token_program: anchor_spl::token::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::FundAgent { amount }.data(),
    }
}

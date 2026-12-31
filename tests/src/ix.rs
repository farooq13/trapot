//! Instruction builders.
//!
//! Each builder mirrors one instruction card from the specification. They take
//! plain wallet addresses and return a ready-to-send `Instruction`, so a test
//! reads like the Given / When / Then in the requirement.

use anchor_lang::{InstructionData, ToAccountMetas};
use anchor_spl::associated_token::{self, get_associated_token_address};
use solana_address::Address;
use solana_instruction::Instruction;
use trapot::constants::{AGENT_SEED, CONFIG_SEED, POSITION_SEED};
use trapot::state::Mandate;

/// The Trapot program id.
pub fn program_id() -> Address {
    trapot::ID
}

/// PDA of the protocol settings: `["config"]`.
pub fn config_pda() -> Address {
    Address::find_program_address(&[CONFIG_SEED], &trapot::ID).0
}

/// The BPF Upgradeable Loader's `ProgramData` account for `program_id`,
/// which stores the current upgrade authority (REQ-43). Derived the same
/// way the loader itself derives it: `["<program id>"]` under the loader.
pub fn program_data_pda(program_id: &Address) -> Address {
    Address::find_program_address(
        &[program_id.as_ref()],
        &anchor_lang::solana_program::bpf_loader_upgradeable::ID,
    )
    .0
}

/// PDA of an agent: `["agent", trader, agent_id (u64, little-endian)]`.
pub fn agent_pda(trader: &Address, agent_id: u64) -> Address {
    Address::find_program_address(
        &[AGENT_SEED, trader.as_ref(), &agent_id.to_le_bytes()],
        &trapot::ID,
    )
    .0
}

/// PDA of a position: `["position", agent, mint]`.
pub fn position_pda(agent: &Address, mint: &Address) -> Address {
    Address::find_program_address(&[POSITION_SEED, agent.as_ref(), mint.as_ref()], &trapot::ID).0
}

/// The agent's token balance for `mint`: the associated token account of the
/// agent PDA. Used for both the USDC vault (`mint = usdc_mint`) and a
/// token vault (`mint` = the traded token).
pub fn agent_token_vault(agent: &Address, mint: &Address) -> Address {
    get_associated_token_address(agent, mint)
}

/// mock-swap's own mint-authority PDA: `["authority"]` under `mock_swap::ID`.
pub fn mock_swap_authority_pda() -> Address {
    Address::find_program_address(&[b"authority"], &mock_swap::ID).0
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
            program: trapot::ID,
            program_data: program_data_pda(&trapot::ID),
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
            usdc_vault: agent_token_vault(&agent, usdc_mint),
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
            usdc_vault: agent_token_vault(&agent, usdc_mint),
            token_program: anchor_spl::token::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::FundAgent { amount }.data(),
    }
}

/// mock-swap's `test_mint_to` (test/local-dev only: mints `amount` of
/// `mint` into `destination`, no access control — see its own doc comment).
pub fn mock_swap_test_mint_to(mint: &Address, destination: &Address, amount: u64) -> Instruction {
    Instruction {
        program_id: mock_swap::ID,
        accounts: mock_swap::accounts::TestMintTo {
            mint: *mint,
            mint_authority: mock_swap_authority_pda(),
            destination: *destination,
            token_program: anchor_spl::token::ID,
        }
        .to_account_metas(None),
        data: mock_swap::instruction::TestMintTo { amount }.data(),
    }
}

/// How a `buy`/`sell` call should route through the mock swap, and how it
/// should misbehave while doing it. Mirrors `mock_swap::Mode`.
#[derive(Clone, Copy)]
pub enum SwapMode {
    Normal,
    Overspend {
        extra: u64,
    },
    Underdeliver {
        short_by: u64,
    },
    DeliverNothing,
    TouchForeign {
        foreign_account: Address,
        foreign_mint: Address,
    },
}

impl SwapMode {
    fn code_and_amount(&self) -> (u8, u64) {
        match self {
            SwapMode::Normal => (0, 0),
            SwapMode::Overspend { extra } => (1, *extra),
            SwapMode::Underdeliver { short_by } => (2, *short_by),
            SwapMode::DeliverNothing => (3, 0),
            SwapMode::TouchForeign { .. } => (4, 0),
        }
    }

    fn foreign_accounts(&self) -> (Option<Address>, Option<Address>) {
        match self {
            SwapMode::TouchForeign {
                foreign_account,
                foreign_mint,
            } => (Some(*foreign_account), Some(*foreign_mint)),
            _ => (None, None),
        }
    }
}

/// Builds the swap route's own account metas and instruction data for one
/// buy or sell, given which side is the source and which is the
/// destination. `agent` signs the CPI (not this outer instruction) via
/// Trapot's own `invoke_signed`, which is why it is still marked as a
/// signer here: `ToAccountMetas` reads that straight from mock-swap's
/// `Route` accounts struct, where `authority` is a `Signer`.
fn route_remaining_accounts(
    agent: &Address,
    usdc_mint: &Address,
    token_mint: &Address,
    source: &Address,
    destination: &Address,
    amount_in: u64,
    mode: SwapMode,
) -> (Vec<solana_instruction::AccountMeta>, Vec<u8>) {
    let (mode_code, misbehavior_amount) = mode.code_and_amount();
    let (foreign, foreign_mint) = mode.foreign_accounts();
    let mut accounts = mock_swap::accounts::Route {
        authority: *agent,
        usdc_mint: *usdc_mint,
        token_mint: *token_mint,
        mint_authority: mock_swap_authority_pda(),
        source: *source,
        destination: *destination,
        foreign,
        foreign_mint,
        token_program: anchor_spl::token::ID,
    }
    .to_account_metas(None);
    // `to_account_metas` marks `authority` (the agent PDA) as a signer,
    // because mock-swap's own `Route` accounts type it as `Signer<'info>`.
    // Nobody holds that PDA's private key, so the *outer* `buy`/`sell`
    // instruction — the one this list is forwarded on as remaining_accounts
    // — must not claim it needs a real signature, or building the
    // transaction itself fails before it is ever sent. Trapot grants it
    // signer status only for the inner CPI call it makes to mock-swap,
    // using `invoke_signed` (see `instructions::swap::invoke_swap_route`).
    accounts[0].is_signer = false;
    let data = mock_swap::instruction::Route {
        amount_in,
        mode: mode_code,
        misbehavior_amount,
    }
    .data();
    (accounts, data)
}

/// IX-04 `buy`: spend `amount_in` USDC for at least `min_amount_out` of
/// `token_mint`, through the mock swap in `mode`.
#[allow(clippy::too_many_arguments)]
pub fn buy(
    agent_wallet: &Address,
    trader: &Address,
    agent_id: u64,
    usdc_mint: &Address,
    token_mint: &Address,
    amount_in: u64,
    min_amount_out: u64,
    mode: SwapMode,
) -> Instruction {
    let agent = agent_pda(trader, agent_id);
    let usdc_vault = agent_token_vault(&agent, usdc_mint);
    let token_vault = agent_token_vault(&agent, token_mint);
    let mut accounts = trapot::accounts::Buy {
        agent_wallet: *agent_wallet,
        config: config_pda(),
        agent,
        usdc_vault,
        token_mint: *token_mint,
        token_vault,
        position: position_pda(&agent, token_mint),
        swap_program: mock_swap::ID,
        token_program: anchor_spl::token::ID,
        associated_token_program: associated_token::ID,
        system_program: anchor_lang::system_program::ID,
    }
    .to_account_metas(None);

    let (route_accounts, swap_data) = route_remaining_accounts(
        &agent,
        usdc_mint,
        token_mint,
        &usdc_vault,
        &token_vault,
        amount_in,
        mode,
    );
    accounts.extend(route_accounts);

    Instruction {
        program_id: trapot::ID,
        accounts,
        data: trapot::instruction::Buy {
            amount_in,
            min_amount_out,
            swap_data,
        }
        .data(),
    }
}

/// IX-05 `sell`: sell `tokens_in` of `token_mint` for at least
/// `min_usdc_out`, through the mock swap in `mode`. `seller` may be the
/// agent wallet or the trader (REQ-24).
#[allow(clippy::too_many_arguments)]
pub fn sell(
    seller: &Address,
    trader: &Address,
    agent_id: u64,
    usdc_mint: &Address,
    token_mint: &Address,
    tokens_in: u64,
    min_usdc_out: u64,
    mode: SwapMode,
) -> Instruction {
    let agent = agent_pda(trader, agent_id);
    let usdc_vault = agent_token_vault(&agent, usdc_mint);
    let token_vault = agent_token_vault(&agent, token_mint);
    let mut accounts = trapot::accounts::Sell {
        seller: *seller,
        config: config_pda(),
        agent,
        usdc_vault,
        token_vault,
        token_mint: *token_mint,
        position: position_pda(&agent, token_mint),
        swap_program: mock_swap::ID,
        token_program: anchor_spl::token::ID,
    }
    .to_account_metas(None);

    let (route_accounts, swap_data) = route_remaining_accounts(
        &agent,
        usdc_mint,
        token_mint,
        &token_vault,
        &usdc_vault,
        tokens_in,
        mode,
    );
    accounts.extend(route_accounts);

    Instruction {
        program_id: trapot::ID,
        accounts,
        data: trapot::instruction::Sell {
            tokens_in,
            min_usdc_out,
            swap_data,
        }
        .data(),
    }
}

/// IX-06 `pause_agent`.
pub fn pause_agent(signer: &Address, trader: &Address, agent_id: u64) -> Instruction {
    Instruction {
        program_id: trapot::ID,
        accounts: trapot::accounts::PauseAgent {
            signer: *signer,
            agent: agent_pda(trader, agent_id),
        }
        .to_account_metas(None),
        data: trapot::instruction::PauseAgent {}.data(),
    }
}

/// IX-07 `withdraw_usdc`.
pub fn withdraw_usdc(
    trader: &Address,
    agent_id: u64,
    usdc_mint: &Address,
    amount: u64,
) -> Instruction {
    let agent = agent_pda(trader, agent_id);
    Instruction {
        program_id: trapot::ID,
        accounts: trapot::accounts::WithdrawUsdc {
            trader: *trader,
            config: config_pda(),
            agent,
            usdc_vault: agent_token_vault(&agent, usdc_mint),
            trader_usdc: get_associated_token_address(trader, usdc_mint),
            token_program: anchor_spl::token::ID,
        }
        .to_account_metas(None),
        data: trapot::instruction::WithdrawUsdc { amount }.data(),
    }
}
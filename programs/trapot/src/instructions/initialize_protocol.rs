use anchor_lang::prelude::*;
use anchor_lang::solana_program::bpf_loader_upgradeable::UpgradeableLoaderState;
use anchor_spl::token::Mint;

use crate::constants::CONFIG_SEED;
use crate::error::TrapotError;
use crate::state::ProtocolConfig;

/// IX-01. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    /// Pays the rent for `config` and becomes the protocol admin. Must be
    /// the wallet that deployed this program (REQ-43), checked against
    /// `program_data` below.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// The settings account. `init` makes a second initialization fail in the
    /// System program (REQ-02): the account already exists.
    #[account(
        init,
        payer = admin,
        space = 8 + ProtocolConfig::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, ProtocolConfig>,

    /// The quote token (USDC). Typed as a legacy SPL mint: Token-2022 tokens
    /// are out of scope for the proof of concept.
    pub quote_mint: Account<'info, Mint>,

    /// CHECK: only its address is stored; must be executable (REQ-44),
    /// checked in the handler rather than by an Anchor constraint so the
    /// refusal reason is our own named error, not a generic Anchor one.
    pub swap_program: UncheckedAccount<'info>,

    /// This program's own program account. Its `programdata_address` field
    /// names the `program_data` account below; comparing the two is how we
    /// confirm `program_data` was not swapped for an unrelated account.
    ///
    /// CHECK: verified against `crate::ID` and matched to `program_data`
    /// inside the handler.
    pub program: UncheckedAccount<'info>,

    /// The upgradeable loader's record for this program, which stores the
    /// current upgrade authority. Only that authority may have deployed (and
    /// so may initialize) the program (REQ-43).
    ///
    /// CHECK: deserialized and matched against `admin` inside the handler.
    pub program_data: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeProtocol>, funds_ceiling: u64) -> Result<()> {
    // REQ-43: only the program's own deployer (its current upgrade
    // authority) may initialize the protocol settings. This is checked in
    // three steps: `program` really is this program, `program_data` really
    // is *that* program's data account, and `admin` really is the authority
    // recorded in it.
    require_keys_eq!(
        *ctx.accounts.program.key,
        crate::ID,
        TrapotError::NotDeployer
    );

    let program_state: UpgradeableLoaderState =
        bincode::deserialize(&ctx.accounts.program.try_borrow_data()?)
            .map_err(|_| TrapotError::NotDeployer)?;
    let programdata_address = match program_state {
        UpgradeableLoaderState::Program {
            programdata_address,
        } => programdata_address,
        _ => return err!(TrapotError::NotDeployer),
    };
    require_keys_eq!(
        programdata_address,
        *ctx.accounts.program_data.key,
        TrapotError::NotDeployer
    );

    let program_data_state: UpgradeableLoaderState =
        bincode::deserialize(&ctx.accounts.program_data.try_borrow_data()?)
            .map_err(|_| TrapotError::NotDeployer)?;
    let upgrade_authority = match program_data_state {
        UpgradeableLoaderState::ProgramData {
            upgrade_authority_address,
            ..
        } => upgrade_authority_address,
        _ => return err!(TrapotError::NotDeployer),
    };
    require!(
        upgrade_authority == Some(*ctx.accounts.admin.key),
        TrapotError::NotDeployer
    );

    // REQ-44: the allowed swap program must itself be a deployed program.
    require!(
        ctx.accounts.swap_program.executable,
        TrapotError::SwapProgramNotExecutable
    );

    // REQ-01: record the settings.
    let config = &mut ctx.accounts.config;
    config.admin = *ctx.accounts.admin.key;
    config.quote_mint = ctx.accounts.quote_mint.key();
    config.swap_program = *ctx.accounts.swap_program.key;
    config.funds_ceiling = funds_ceiling;
    config.total_funded = 0;
    config.bump = ctx.bumps.config;

    Ok(())
}
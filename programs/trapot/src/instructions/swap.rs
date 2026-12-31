//! Shared plumbing for IX-04 (`buy`) and IX-05 (`sell`): routing a trade
//! through the one allowed swap program and checking what it actually did.
//!
//! Real Solana programs cannot assume anything about a CPI's effects beyond
//! what they measure themselves. Everything here exists to turn "we called
//! the swap program" into "we know exactly how much moved, and refuse if it
//! moved anything else" (REQ-17, REQ-20, REQ-21, REQ-46, REQ-48 to REQ-50).

use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke_signed;
use anchor_spl::token::TokenAccount;

use crate::error::TrapotError;

/// The instruction discriminator every allowed swap call must begin with:
/// Anchor's `sha256("global:route")[..8]`. The mock swap program used in
/// tests and local development names its one instruction `route` so this
/// matches it exactly; wiring in a real venue (TRP-030) replaces this
/// constant with whatever that venue's own route instruction expects.
pub const ROUTE_DISCRIMINATOR: [u8; 8] = [229, 23, 203, 151, 122, 227, 173, 42];

/// Calls the allowed swap program with `swap_data`, forwarding
/// `remaining_accounts` unchanged and signing as the agent PDA.
///
/// REQ-17 (part 2): refuses if `swap_data` is not a call to the one
/// instruction this program recognizes, so the allowed swap program cannot
/// be made to run some other, unexpected instruction on our behalf.
pub fn invoke_swap_route<'info>(
    swap_program: &AccountInfo<'info>,
    remaining_accounts: &[AccountInfo<'info>],
    swap_data: &[u8],
    agent_key: &Pubkey,
    agent_signer_seeds: &[&[u8]],
) -> Result<()> {
    require!(
        swap_data.len() >= 8 && swap_data[..8] == ROUTE_DISCRIMINATOR,
        TrapotError::SwapProgramNotAllowed
    );

    // The outer `buy`/`sell` instruction the client submits cannot mark the
    // agent PDA as a signer — nobody holds its private key, so the SDK's own
    // transaction signing would refuse to build it. Its signer status is
    // granted only here, for this inner CPI, by `invoke_signed` matching
    // `agent_signer_seeds`; every other remaining account keeps whatever
    // signer/writable flags the outer instruction gave it (none of the rest
    // need `invoke_signed` elevation, since nothing else in a route is typed
    // `Signer` in the venues this forwards to).
    let account_metas: Vec<AccountMeta> = remaining_accounts
        .iter()
        .map(|account| AccountMeta {
            pubkey: *account.key,
            is_signer: account.is_signer || account.key == agent_key,
            is_writable: account.is_writable,
        })
        .collect();

    let instruction = Instruction {
        program_id: *swap_program.key,
        accounts: account_metas,
        data: swap_data.to_vec(),
    };

    let mut cpi_account_infos: Vec<AccountInfo<'info>> = remaining_accounts.to_vec();
    cpi_account_infos.push(swap_program.clone());

    invoke_signed(&instruction, &cpi_account_infos, &[agent_signer_seeds])?;
    Ok(())
}

/// A token account's balance, snapshotted so it can be compared again after
/// the swap CPI runs.
pub struct TokenSnapshot {
    pub address: Pubkey,
    pub amount: u64,
}

/// Snapshots the balance of every token account among `remaining_accounts`
/// that this agent controls (`token::authority == agent`) and is *not* one
/// of the two accounts the trade is already allowed to touch — the set
/// REQ-50 forbids the swap from changing.
///
/// Deliberately tolerant of accounts that are not token accounts at all (a
/// route's own PDAs, the token program itself): anything that does not
/// parse as one is simply not a balance to protect.
pub fn snapshot_foreign_balances<'info>(
    remaining_accounts: &[AccountInfo<'info>],
    agent: &Pubkey,
    known_accounts: &[Pubkey],
) -> Vec<TokenSnapshot> {
    remaining_accounts
        .iter()
        .filter(|account| !known_accounts.contains(account.key))
        .filter_map(|account| {
            let data = account.try_borrow_data().ok()?;
            let token_account = TokenAccount::try_deserialize(&mut data.as_ref()).ok()?;
            (token_account.owner == *agent).then_some(TokenSnapshot {
                address: *account.key,
                amount: token_account.amount,
            })
        })
        .collect()
}

/// REQ-50: refuses the trade if any snapshotted foreign balance changed.
pub fn require_foreign_balances_unchanged(
    remaining_accounts: &[AccountInfo],
    before: &[TokenSnapshot],
) -> Result<()> {
    for snapshot in before {
        let current = remaining_accounts
            .iter()
            .find(|account| *account.key == snapshot.address)
            .expect("snapshotted account must still be present in remaining_accounts");
        let data = current
            .try_borrow_data()
            .map_err(|_| TrapotError::ForeignAssetTouched)?;
        let token_account = TokenAccount::try_deserialize(&mut data.as_ref())
            .map_err(|_| TrapotError::ForeignAssetTouched)?;
        require!(
            token_account.amount == snapshot.amount,
            TrapotError::ForeignAssetTouched
        );
    }
    Ok(())
}
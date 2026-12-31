//! A fresh LiteSVM world for one test.
//!
//! `TestEnv::new()` loads the compiled Trapot program and the mock swap
//! program (TRP-011), creates a USDC mint and a second "token" mint — both
//! minted on demand through the mock swap's own `test_mint_to` instruction,
//! since its PDA is their mint authority (see the module doc on
//! `mock_swap::TestMintTo`) — and airdrops SOL to a small cast of wallets.
//! Every test builds its own environment, so tests are independent and can
//! run in parallel.
//!
//! Both programs must be built first (`anchor build` or `cargo build-sbf`
//! for each). Their paths are read from `TRAPOT_SO` / `MOCK_SWAP_SO`, or
//! default to `target/deploy/<name>.so`.

use std::path::PathBuf;

use anchor_lang::{AccountDeserialize, AccountSerialize};
use litesvm::types::{FailedTransactionMetadata, TransactionMetadata};
use litesvm::LiteSVM;
use litesvm_token::CreateMint;
use solana_address::Address;
use solana_clock::Clock;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_loader_v3_interface::state::UpgradeableLoaderState;
use solana_signer::Signer;
use solana_transaction::Transaction;
use trapot::state::{Agent, AgentStatus, Mandate, Position, ProtocolConfig};

use crate::ix;

/// USDC has 6 decimals: one whole USDC is 1,000,000 base units.
pub const USDC_DECIMALS: u8 = 6;
pub const USDC: u64 = 1_000_000;
/// The mock "token" (T in the specification's examples) also uses 6
/// decimals, purely so the fixed-rate arithmetic in `mock_swap` stays simple.
pub const TOKEN_DECIMALS: u8 = 6;

/// Seconds in one day, used for expiry times.
pub const DAY: i64 = 86_400;

pub type TxResult = Result<TransactionMetadata, FailedTransactionMetadata>;

pub struct TestEnv {
    pub svm: LiteSVM,
    /// Signs `initialize_protocol` and becomes the admin.
    pub admin: Keypair,
    /// Owns agents and funds them.
    pub trader: Keypair,
    /// The wallet named in a mandate as the agent wallet.
    pub agent_wallet: Keypair,
    /// The wallet named in a mandate as the guardian.
    pub guardian: Keypair,
    /// A wallet with no role, used to try forbidden actions.
    pub stranger: Keypair,
    pub usdc_mint: Address,
    /// The traded token ("T" in the specification's examples).
    pub token_mint: Address,
}

impl Default for TestEnv {
    fn default() -> Self {
        Self::new()
    }
}

impl TestEnv {
    fn program_path(env_var: &str, file_name: &str) -> PathBuf {
        std::env::var_os(env_var)
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("../target/deploy/{file_name}"))
            })
    }

    pub fn new() -> Self {
        let mut svm = LiteSVM::new();

        for (program_id, env_var, file_name) in [
            (trapot::ID, "TRAPOT_SO", "trapot.so"),
            (mock_swap::ID, "MOCK_SWAP_SO", "mock_swap.so"),
        ] {
            let path = Self::program_path(env_var, file_name);
            svm.add_program_from_file(program_id, &path)
                .unwrap_or_else(|error| {
                    panic!(
                        "could not load program {program_id} from {}: {error:?}\n\
                     Build it first with `anchor build` (or `cargo build-sbf`).",
                        path.display()
                    )
                });
        }

        let admin = funded_wallet(&mut svm);
        let trader = funded_wallet(&mut svm);
        let agent_wallet = funded_wallet(&mut svm);
        let guardian = funded_wallet(&mut svm);
        let stranger = funded_wallet(&mut svm);

        // `add_program_from_file` deploys Trapot with no upgrade authority
        // (`upgrade_authority_address: None`), so nobody could ever pass its
        // own REQ-43 check as written. Rewrite just the metadata header of
        // the ProgramData account to name `admin` as the authority — the
        // program bytes that follow are left untouched.
        let programdata_address = ix::program_data_pda(&trapot::ID);
        let mut programdata_account = svm
            .get_account(&programdata_address)
            .expect("Trapot's ProgramData account should exist after loading it");
        let metadata_len = UpgradeableLoaderState::size_of_programdata_metadata();
        let metadata = bincode::serialize(&UpgradeableLoaderState::ProgramData {
            slot: 0,
            upgrade_authority_address: Some(admin.pubkey()),
        })
        .expect("serialize the ProgramData metadata");
        programdata_account.data[..metadata_len].copy_from_slice(&metadata);
        svm.set_account(programdata_address, programdata_account)
            .expect("rewrite Trapot's ProgramData account's upgrade authority");

        // Both mints are minted only through `mock_swap::test_mint_to`
        // (its PDA is their authority), so the same mint used for a real
        // swap's internal crediting also works for a test's own `give_usdc`
        // / `give_token` fixtures — one mint, one authority, no special case.
        let mock_swap_authority = ix::mock_swap_authority_pda();
        let usdc_mint = CreateMint::new(&mut svm, &admin)
            .authority(&mock_swap_authority)
            .decimals(USDC_DECIMALS)
            .send()
            .expect("create the USDC mint");
        // Both authorities start active (not revoked) — mock-swap needs its
        // own mint authority to simulate a sale's payout, and a non-revoked
        // freeze authority is the realistic "not yet vetted" starting state
        // REQ-19's own test deliberately exercises.
        let token_mint = CreateMint::new(&mut svm, &admin)
            .authority(&mock_swap_authority)
            .freeze_authority(&mock_swap_authority)
            .decimals(TOKEN_DECIMALS)
            .send()
            .expect("create the token mint");

        Self {
            svm,
            admin,
            trader,
            agent_wallet,
            guardian,
            stranger,
            usdc_mint,
            token_mint,
        }
    }

    // --- sending transactions ------------------------------------------

    /// Sends one instruction. The first signer pays the fee.
    #[allow(clippy::result_large_err)]
    pub fn send(&mut self, instruction: Instruction, signers: &[&Keypair]) -> TxResult {
        let payer = signers[0].pubkey();
        let tx = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&payer),
            signers,
            self.svm.latest_blockhash(),
        );
        let result = self.svm.send_transaction(tx);
        // Each transaction gets a new blockhash so that an identical
        // transaction sent twice is not rejected as a duplicate.
        self.svm.expire_blockhash();
        result
    }

    // --- time -----------------------------------------------------------

    /// The cluster clock, in unix seconds.
    pub fn now(&self) -> i64 {
        self.svm.get_sysvar::<Clock>().unix_timestamp
    }

    /// Moves the cluster clock to `unix_timestamp`.
    pub fn set_unix_time(&mut self, unix_timestamp: i64) {
        let mut clock = self.svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        self.svm.set_sysvar(&clock);
    }

    // --- tokens -----------------------------------------------------------

    /// Gives `owner` an associated token account for `mint` holding `amount`
    /// base units (creating the account first if needed), by calling
    /// `mock_swap::test_mint_to`. Used for both `usdc_mint` and `token_mint`.
    #[allow(clippy::result_large_err)]
    pub fn mint_to_owner(&mut self, mint: &Address, owner: &Address, amount: u64) -> Address {
        let ata = anchor_spl::associated_token::get_associated_token_address(owner, mint);
        if self.svm.get_account(&ata).is_none() {
            let admin = self.admin.insecure_clone();
            let create_ata_ix =
                spl_associated_token_account_instruction(&admin.pubkey(), owner, mint);
            expect_setup(
                self.send(create_ata_ix, &[&admin]),
                "create a token account",
            );
        }
        if amount > 0 {
            let mint_ix = ix::mock_swap_test_mint_to(mint, &ata, amount);
            let admin = self.admin.insecure_clone();
            expect_setup(self.send(mint_ix, &[&admin]), "test_mint_to");
        }
        ata
    }

    /// Gives `owner` a USDC account holding `amount` base units.
    pub fn give_usdc(&mut self, owner: &Address, amount: u64) -> Address {
        let usdc_mint = self.usdc_mint;
        self.mint_to_owner(&usdc_mint, owner, amount)
    }

    /// Gives `owner` a token ("T") account holding `amount` base units.
    pub fn give_token(&mut self, owner: &Address, amount: u64) -> Address {
        let token_mint = self.token_mint;
        self.mint_to_owner(&token_mint, owner, amount)
    }

    /// Token balance of any SPL token account (0 if it does not exist).
    pub fn token_balance(&self, token_account: &Address) -> u64 {
        litesvm_token::get_spl_account::<litesvm_token::spl_token::state::Account>(
            &self.svm,
            token_account,
        )
        .map(|account| account.amount)
        .unwrap_or(0)
    }

    // --- reading program state ------------------------------------------

    pub fn config(&self) -> Option<ProtocolConfig> {
        self.read(&ix::config_pda())
    }

    pub fn agent(&self, trader: &Address, agent_id: u64) -> Option<Agent> {
        self.read(&ix::agent_pda(trader, agent_id))
    }

    pub fn position(&self, agent: &Address, mint: &Address) -> Option<Position> {
        self.read(&ix::position_pda(agent, mint))
    }

    fn read<T: AccountDeserialize>(&self, address: &Address) -> Option<T> {
        let account = self.svm.get_account(address)?;
        T::try_deserialize(&mut account.data.as_slice()).ok()
    }

    // --- Given-steps shared by many tests --------------------------------

    /// A valid default mandate: the standard test fixture from the spec
    /// (maximum trade 200 USDC, maximum loss 100 USDC, an expiry a week
    /// ahead). The token criteria are off here because `token_mint` itself
    /// keeps an active mint authority throughout every test (mock-swap
    /// needs it to simulate payouts) — REQ-18 and REQ-19 each build their
    /// own mandate with the relevant criterion turned on instead.
    pub fn default_mandate(&self) -> Mandate {
        Mandate {
            agent_wallet: self.agent_wallet.pubkey(),
            guardian: Some(self.guardian.pubkey()),
            max_trade: 200 * USDC,
            max_loss: 100 * USDC,
            expires_at: self.now() + 7 * DAY,
            require_no_mint_authority: false,
            require_no_freeze_authority: false,
        }
    }

    /// Given an initialized protocol with the given funds ceiling, allowing
    /// `mock_swap` as the one swap program.
    pub fn init_protocol(&mut self, funds_ceiling: u64) {
        let ix = ix::initialize_protocol(
            &self.admin.pubkey(),
            &self.usdc_mint,
            &mock_swap::ID,
            funds_ceiling,
        );
        let admin = self.admin.insecure_clone();
        expect_setup(self.send(ix, &[&admin]), "initialize_protocol");
    }

    /// Given an Active agent owned by the default trader, with `agent_id`.
    pub fn create_default_agent(&mut self, agent_id: u64) {
        let mandate = self.default_mandate();
        let ix = ix::create_agent(&self.trader.pubkey(), &self.usdc_mint, agent_id, mandate);
        let trader = self.trader.insecure_clone();
        expect_setup(self.send(ix, &[&trader]), "create_agent");
    }

    /// Given an Active, funded agent (`agent_id`) holding `usdc_amount` USDC.
    pub fn create_and_fund_default_agent(&mut self, agent_id: u64, usdc_amount: u64) {
        self.create_default_agent(agent_id);
        let trader_pubkey = self.trader.pubkey();
        self.give_usdc(&trader_pubkey, usdc_amount);
        let ix = ix::fund_agent(
            &trader_pubkey,
            &trader_pubkey,
            agent_id,
            &self.usdc_mint,
            usdc_amount,
        );
        let trader = self.trader.insecure_clone();
        expect_setup(self.send(ix, &[&trader]), "fund_agent");
    }

    // --- test-only state edits -------------------------------------------
    //
    // Some Given-steps describe states that only later instructions can reach
    // (a Halted agent needs IX-05, a nearly full ceiling needs many fundings).
    // Instead of waiting for those instructions, a test writes the state
    // directly. This is only possible in a test environment, never on-chain.

    /// Overwrites an agent's status.
    pub fn force_agent_status(&mut self, trader: &Address, agent_id: u64, status: AgentStatus) {
        let address = ix::agent_pda(trader, agent_id);
        let mut agent = self.agent(trader, agent_id).expect("agent exists");
        agent.status = status;
        self.write(&address, &agent);
    }

    /// Overwrites the protocol's total funded amount.
    pub fn force_total_funded(&mut self, total_funded: u64) {
        let address = ix::config_pda();
        let mut config = self.config().expect("protocol is initialized");
        config.total_funded = total_funded;
        self.write(&address, &config);
    }

    /// Overwrites an agent's net realized result, so a test can start a sale
    /// close to the mandate's loss limit without first placing many trades.
    pub fn force_realized_result(&mut self, trader: &Address, agent_id: u64, realized_result: i64) {
        let address = ix::agent_pda(trader, agent_id);
        let mut agent = self.agent(trader, agent_id).expect("agent exists");
        agent.realized_result = realized_result;
        self.write(&address, &agent);
    }

    fn write<T: AccountSerialize>(&mut self, address: &Address, value: &T) {
        let mut account = self.svm.get_account(address).expect("account exists");
        let mut data = Vec::new();
        value
            .try_serialize(&mut data)
            .expect("serialize the account");
        account.data = data;
        self.svm
            .set_account(*address, account)
            .expect("write the account");
    }
}

/// A new wallet holding 100 SOL.
fn funded_wallet(svm: &mut LiteSVM) -> Keypair {
    let wallet = Keypair::new();
    svm.airdrop(&wallet.pubkey(), 100_000_000_000)
        .expect("airdrop SOL");
    wallet
}

/// Fails the test with a clear message when a Given-step does not succeed.
#[track_caller]
fn expect_setup(result: TxResult, step: &str) {
    crate::assert::expect_ok(result, &format!("the setup step `{step}`"));
}

/// Builds the Associated Token program's `create` instruction directly
/// (rather than depending on `anchor_spl::associated_token::Create`'s own
/// CPI-only builder), since this is called from the test driver, not from
/// inside a program. `payer` funds the new account and signs; `owner` is the
/// wallet the token account belongs to and need not sign at all.
fn spl_associated_token_account_instruction(
    payer: &Address,
    owner: &Address,
    mint: &Address,
) -> Instruction {
    let ata = anchor_spl::associated_token::get_associated_token_address(owner, mint);
    Instruction {
        program_id: anchor_spl::associated_token::ID,
        accounts: vec![
            solana_instruction::AccountMeta::new(payer.to_owned(), true),
            solana_instruction::AccountMeta::new(ata, false),
            solana_instruction::AccountMeta::new_readonly(owner.to_owned(), false),
            solana_instruction::AccountMeta::new_readonly(mint.to_owned(), false),
            solana_instruction::AccountMeta::new_readonly(anchor_lang::system_program::ID, false),
            solana_instruction::AccountMeta::new_readonly(anchor_spl::token::ID, false),
        ],
        data: vec![],
    }
}
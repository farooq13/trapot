//! A fresh LiteSVM world for one test.
//!
//! `TestEnv::new()` loads the compiled program, creates a USDC mint and
//! airdrops SOL to a small cast of wallets. Every test builds its own
//! environment, so tests are independent and can run in parallel.
//!
//! The program must be built first (`anchor build` or `cargo build-sbf`). Its
//! path is read from `TRAPOT_SO` or defaults to `target/deploy/trapot.so`.

use std::path::PathBuf;

use anchor_lang::{AccountDeserialize, AccountSerialize};
use litesvm::types::{FailedTransactionMetadata, TransactionMetadata};
use litesvm::LiteSVM;
use litesvm_token::{CreateAssociatedTokenAccount, CreateMint, MintTo};
use solana_address::Address;
use solana_clock::Clock;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_signer::Signer;
use solana_transaction::Transaction;
use trapot::state::{Agent, AgentStatus, Mandate, ProtocolConfig};

use crate::ix;

/// USDC has 6 decimals: one whole USDC is 1,000,000 base units.
pub const USDC_DECIMALS: u8 = 6;
pub const USDC: u64 = 1_000_000;

/// Stand-in for the allowed swap program until the mock swap program exists
/// (TRP-011). The SPL Token program is a real, executable program, which is
/// all IX-01 needs from it today.
pub const SWAP_PROGRAM_STAND_IN: Address = anchor_spl::token::ID;

/// Seconds in one day, used for expiry times.
pub const DAY: i64 = 86_400;

// `FailedTransactionMetadata` (LiteSVM's own type, not ours to shrink) is
// large, which clippy flags on every function returning this alias. Test
// helpers are not a hot path, so the extra copy is an acceptable trade for
// matching LiteSVM's own API shape everywhere in this crate.
#[allow(clippy::result_large_err)]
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
    usdc_mint_authority: Keypair,
}

impl Default for TestEnv {
    fn default() -> Self {
        Self::new()
    }
}

impl TestEnv {
    /// Where the compiled program is read from.
    fn program_path() -> PathBuf {
        std::env::var_os("TRAPOT_SO")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/deploy/trapot.so")
            })
    }

    pub fn new() -> Self {
        let mut svm = LiteSVM::new();

        let path = Self::program_path();
        svm.add_program_from_file(trapot::ID, &path)
            .unwrap_or_else(|error| {
                panic!(
                    "could not load the Trapot program from {}: {error:?}\n\
                 Build it first with `anchor build` (or `cargo build-sbf`).",
                    path.display()
                )
            });

        let admin = funded_wallet(&mut svm);
        let trader = funded_wallet(&mut svm);
        let agent_wallet = funded_wallet(&mut svm);
        let guardian = funded_wallet(&mut svm);
        let stranger = funded_wallet(&mut svm);
        let usdc_mint_authority = funded_wallet(&mut svm);

        let usdc_mint = CreateMint::new(&mut svm, &admin)
            .authority(&usdc_mint_authority.pubkey())
            .decimals(USDC_DECIMALS)
            .send()
            .expect("create the USDC mint");

        Self {
            svm,
            admin,
            trader,
            agent_wallet,
            guardian,
            stranger,
            usdc_mint,
            usdc_mint_authority,
        }
    }

    // --- sending transactions ------------------------------------------

    /// Sends one instruction. The first signer pays the fee.
    // See the note on `TxResult` for why this large `Err` variant is fine here.
    #[allow(clippy::result_large_err)]
    pub fn send(&mut self, ix: Instruction, signers: &[&Keypair]) -> TxResult {
        let payer = signers[0].pubkey();
        let tx = Transaction::new_signed_with_payer(
            &[ix],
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

    // --- tokens ---------------------------------------------------------

    /// Gives `owner` an associated USDC account holding `amount` base units
    /// and returns its address.
    pub fn give_usdc(&mut self, owner: &Address, amount: u64) -> Address {
        let ata = CreateAssociatedTokenAccount::new(&mut self.svm, &self.admin, &self.usdc_mint)
            .owner(owner)
            .send()
            .expect("create a USDC token account");
        if amount > 0 {
            MintTo::new(&mut self.svm, &self.admin, &self.usdc_mint, &ata, amount)
                .owner(&self.usdc_mint_authority)
                .send()
                .expect("mint USDC");
        }
        ata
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

    fn read<T: AccountDeserialize>(&self, address: &Address) -> Option<T> {
        let account = self.svm.get_account(address)?;
        T::try_deserialize(&mut account.data.as_slice()).ok()
    }

    // --- Given-steps shared by many tests --------------------------------

    /// A valid default mandate: the standard test fixture from the spec
    /// (maximum trade 200 USDC, maximum loss 100 USDC, an expiry a week
    /// ahead, both token criteria on).
    pub fn default_mandate(&self) -> Mandate {
        Mandate {
            agent_wallet: self.agent_wallet.pubkey(),
            guardian: Some(self.guardian.pubkey()),
            max_trade: 200 * USDC,
            max_loss: 100 * USDC,
            expires_at: self.now() + 7 * DAY,
            require_no_mint_authority: true,
            require_no_freeze_authority: true,
        }
    }

    /// Given an initialized protocol with the given funds ceiling.
    ///
    /// Panics if the call fails. Use this (Sprint 2 onward) once IX-01 is
    /// implemented and this Given-step must always succeed.
    pub fn init_protocol(&mut self, funds_ceiling: u64) {
        expect_setup(self.try_init_protocol(funds_ceiling), "initialize_protocol");
    }

    /// Same as [`Self::init_protocol`], but returns the result instead of
    /// asserting success.
    ///
    /// For the Sprint 1 requirement tests (TRP-012): IX-01 is still a
    /// tests-first stub, so this Given-step cannot succeed yet. Tests use
    /// this method so that the setup itself does not panic, and check
    /// afterwards (with `env.config()`) whether it actually ran.
    #[allow(clippy::result_large_err)]
    pub fn try_init_protocol(&mut self, funds_ceiling: u64) -> TxResult {
        let ix = ix::initialize_protocol(
            &self.admin.pubkey(),
            &self.usdc_mint,
            &SWAP_PROGRAM_STAND_IN,
            funds_ceiling,
        );
        let admin = self.admin.insecure_clone();
        self.send(ix, &[&admin])
    }

    /// Given an Active agent owned by the default trader. Panics on failure;
    /// see [`Self::init_protocol`] for why.
    pub fn create_default_agent(&mut self, agent_id: u64) {
        expect_setup(self.try_create_default_agent(agent_id), "create_agent");
    }

    /// Same as [`Self::create_default_agent`], but returns the result
    /// instead of asserting success. See [`Self::try_init_protocol`].
    #[allow(clippy::result_large_err)]
    pub fn try_create_default_agent(&mut self, agent_id: u64) -> TxResult {
        let mandate = self.default_mandate();
        let ix = ix::create_agent(&self.trader.pubkey(), &self.usdc_mint, agent_id, mandate);
        let trader = self.trader.insecure_clone();
        self.send(ix, &[&trader])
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

//! Assertions about *why* a transaction failed.
//!
//! A refusal requirement says the program must refuse an action for a
//! specific reason, so a bare `is_err()` is not enough: a stub that always
//! fails would pass every refusal test. These helpers compare the exact
//! custom error code.

use anchor_lang::error::ERROR_CODE_OFFSET;
use litesvm::types::{FailedTransactionMetadata, TransactionMetadata};
use solana_instruction::error::InstructionError;
use solana_transaction_error::TransactionError;
use trapot::error::TrapotError;

/// The on-chain number of a named Trapot error (6000 + its position).
pub fn code(error: TrapotError) -> u32 {
    ERROR_CODE_OFFSET + error as u32
}

/// The custom error code a failed transaction returned, if any.
pub fn custom_code(failed: &FailedTransactionMetadata) -> Option<u32> {
    match &failed.err {
        TransactionError::InstructionError(_, InstructionError::Custom(code)) => Some(*code),
        _ => None,
    }
}

/// Panics unless the transaction succeeded; prints the program logs so the
/// reason is visible when a setup step fails.
#[track_caller]
pub fn expect_ok(
    result: Result<TransactionMetadata, FailedTransactionMetadata>,
    what: &str,
) -> TransactionMetadata {
    match result {
        Ok(meta) => meta,
        Err(failed) => panic!(
            "{what} should have succeeded but failed with {:?}\nlogs:\n{}",
            failed.err,
            failed.meta.logs.join("\n")
        ),
    }
}

/// Panics unless the transaction was refused with exactly `expected`.
#[track_caller]
pub fn expect_refused(
    result: Result<TransactionMetadata, FailedTransactionMetadata>,
    expected: TrapotError,
) {
    match result {
        Ok(_) => panic!("expected the call to be refused with {expected:?}, but it succeeded"),
        Err(failed) => {
            let got = custom_code(&failed);
            assert_eq!(
                got,
                Some(code(expected)),
                "refused for the wrong reason (wanted {expected:?}, error {:?})\nlogs:\n{}",
                failed.err,
                failed.meta.logs.join("\n")
            );
        }
    }
}

/// Panics unless the transaction failed (any reason). Use only when the
/// refusal comes from another program, for example the System program's
/// "account already in use", which has no Trapot error code.
#[track_caller]
pub fn expect_failed(result: Result<TransactionMetadata, FailedTransactionMetadata>) {
    if result.is_ok() {
        panic!("expected the call to fail, but it succeeded");
    }
}

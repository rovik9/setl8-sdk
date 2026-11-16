#![forbid(unsafe_code)]
pub mod bindings;
pub mod bindings_lev;
pub mod bindings_vault;
pub mod p30_actions;
mod p30_actions_spec;
mod p30_descriptor;
pub mod p30_devnet;
pub mod settlement;
pub mod transaction;
pub mod vault;
pub use journal_types as journal;

pub mod accounts;
pub mod config;
pub mod extended_generated;
pub mod generated;
pub mod journal_instructions;
pub mod journal_instructions_generated;
pub mod lev;
pub mod lifecycle;
pub mod lifecycle_generated;
pub mod order;
pub mod purchase;
pub mod state;
pub mod wire;
pub use journal_instructions::{
    build_evaluator_batch_plan, EvaluatorBatchInput, EvaluatorBatchPlan,
    JournalInstructionAccounts, JournalInstructionKind, JournalTransactionFormat,
};
pub use purchase::{build_open_account_plan, build_reset_account_plan};

pub use extended_generated::{
    decode_lev_event_cpi, decode_program_error, LevEvent, Market, ProgramErrorInfo, RuleSet,
    SectorConfig, Session, VaultState,
};
pub use purchase::{
    build_open_account, build_reset_account, derive_market, derive_ruleset, derive_vault_pool,
    derive_vault_state, PurchaseAccounts, VaultBuildProfile,
};
pub use state::{decode_market, decode_ruleset, decode_sector_config, decode_vault_state};
pub use wire::DecodeError;

pub use accounts::{decode_trading_account, decode_wallet_profile, AccountDecodeError};
pub use config::DevelopmentConfig;
pub use lev::{
    build_cancel_pass, decode_pass_cancelled_cpi, derive_event_authority, derive_trading_account,
    PassCancelled,
};
pub use lifecycle::{
    build_close_account, build_release_account, build_release_account_plan, build_request_advance,
    decode_account_abandoned_cpi, decode_pass_requested_cpi, derive_product_registry,
    derive_sector_authority, derive_sector_config, derive_vault_trader_state,
    derive_wallet_profile, UnsignedInstructionPlan,
};
pub use lifecycle_generated::{AccountAbandoned, PassRequested, TradingAccount, WalletProfile};
pub use order::{
    decode_order, encode_order, signing_message, IntentKind, OrderIntent, ORDER_LEN,
    SIGNING_MESSAGE_LEN,
};
pub use solana_instruction::{AccountMeta, Instruction};
pub use solana_pubkey::Pubkey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdkError {
    InvalidOrder,
    ReservedNonce,
    InvalidConfiguration,
    WrongProgram,
    InvalidEvent,
}

impl core::fmt::Display for SdkError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOrder => "order must be 48 bytes with a known kind and side",
            Self::ReservedNonce => "nonce zero is reserved",
            Self::InvalidConfiguration => {
                "expected pinned development interface, localnet identity and source program IDs"
            }
            Self::WrongProgram => "instruction was emitted by another program",
            Self::InvalidEvent => "expected a complete event-CPI instruction of the requested type",
        })
    }
}

impl std::error::Error for SdkError {}

use crate::generated::EVENT_CPI_TAG;
use crate::lifecycle_generated::{
    read_account_abandoned, read_pass_requested, AccountAbandoned, PassRequested,
    ACCOUNT_ABANDONED_DISCRIMINATOR, ACCOUNT_ABANDONED_LEN, CLOSE_ACCOUNT_DISCRIMINATOR,
    PASS_REQUESTED_DISCRIMINATOR, PASS_REQUESTED_LEN, RELEASE_ACCOUNT_CU_LIMIT,
    RELEASE_ACCOUNT_DISCRIMINATOR, REQUEST_ADVANCE_DISCRIMINATOR,
};
use crate::{
    derive_event_authority, derive_trading_account, AccountMeta, DevelopmentConfig, Instruction,
    Pubkey, SdkError,
};

pub fn derive_wallet_profile(config: &DevelopmentConfig, trader: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"wallet", trader.as_ref()], config.lev_program_id())
}

pub fn derive_sector_config(config: &DevelopmentConfig) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"config"], config.lev_program_id())
}

pub fn derive_sector_authority(config: &DevelopmentConfig) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"setl8_sector_authority"], config.lev_program_id())
}

pub fn derive_product_registry(config: &DevelopmentConfig) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"product_registry", config.lev_program_id().as_ref()],
        config.vault_program_id(),
    )
}

pub fn derive_vault_trader_state(
    config: &DevelopmentConfig,
    trader: &Pubkey,
    challenge_id: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            b"trader_state",
            config.lev_program_id().as_ref(),
            trader.as_ref(),
            &challenge_id.to_le_bytes(),
        ],
        config.vault_program_id(),
    )
}

fn activity_accounts(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> Vec<AccountMeta> {
    vec![
        AccountMeta::new_readonly(trader, true),
        AccountMeta::new(
            derive_trading_account(config, &trader, challenge_id).0,
            false,
        ),
        AccountMeta::new(derive_wallet_profile(config, &trader).0, false),
        AccountMeta::new_readonly(derive_sector_config(config).0, false),
        AccountMeta::new_readonly(derive_sector_authority(config).0, false),
        AccountMeta::new_readonly(*config.vault_program_id(), false),
        AccountMeta::new_readonly(derive_product_registry(config).0, false),
        AccountMeta::new(
            derive_vault_trader_state(config, &trader, challenge_id).0,
            false,
        ),
        AccountMeta::new_readonly(derive_event_authority(config).0, false),
        AccountMeta::new_readonly(*config.lev_program_id(), false),
    ]
}

pub fn build_request_advance(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> Instruction {
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: activity_accounts(config, trader, challenge_id),
        data: REQUEST_ADVANCE_DISCRIMINATOR.to_vec(),
    }
}

pub fn build_release_account(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> Instruction {
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: activity_accounts(config, trader, challenge_id),
        data: RELEASE_ACCOUNT_DISCRIMINATOR.to_vec(),
    }
}

pub fn build_close_account(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> Instruction {
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: vec![
            AccountMeta::new(trader, true),
            AccountMeta::new(
                derive_trading_account(config, &trader, challenge_id).0,
                false,
            ),
        ],
        data: CLOSE_ACCOUNT_DISCRIMINATOR.to_vec(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedInstructionPlan {
    pub instructions: Vec<Instruction>,
    pub required_signers: Vec<Pubkey>,
    pub compute_unit_limit: u32,
}

pub fn build_release_account_plan(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> UnsignedInstructionPlan {
    let budget = Instruction {
        program_id: solana_pubkey::pubkey!("ComputeBudget111111111111111111111111111111"),
        accounts: vec![],
        data: [vec![2], RELEASE_ACCOUNT_CU_LIMIT.to_le_bytes().to_vec()].concat(),
    };
    UnsignedInstructionPlan {
        instructions: vec![budget, build_release_account(config, trader, challenge_id)],
        required_signers: vec![trader],
        compute_unit_limit: RELEASE_ACCOUNT_CU_LIMIT,
    }
}

fn check_event(
    config: &DevelopmentConfig,
    emitting_program: &Pubkey,
    data: &[u8],
    length: usize,
    discriminator: [u8; 8],
) -> Result<(), SdkError> {
    if emitting_program != config.lev_program_id() {
        return Err(SdkError::WrongProgram);
    }
    if data.len() != length || data[..8] != EVENT_CPI_TAG || data[8..16] != discriminator {
        return Err(SdkError::InvalidEvent);
    }
    Ok(())
}

pub fn decode_pass_requested_cpi(
    config: &DevelopmentConfig,
    emitting_program: &Pubkey,
    data: &[u8],
) -> Result<PassRequested, SdkError> {
    check_event(
        config,
        emitting_program,
        data,
        PASS_REQUESTED_LEN,
        PASS_REQUESTED_DISCRIMINATOR,
    )?;
    read_pass_requested(data).map_err(|_| SdkError::InvalidEvent)
}

pub fn decode_account_abandoned_cpi(
    config: &DevelopmentConfig,
    emitting_program: &Pubkey,
    data: &[u8],
) -> Result<AccountAbandoned, SdkError> {
    check_event(
        config,
        emitting_program,
        data,
        ACCOUNT_ABANDONED_LEN,
        ACCOUNT_ABANDONED_DISCRIMINATOR,
    )?;
    read_account_abandoned(data).map_err(|_| SdkError::InvalidEvent)
}

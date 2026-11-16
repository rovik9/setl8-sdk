use crate::generated::{CANCEL_PASS_DISCRIMINATOR, EVENT_CPI_TAG, PASS_CANCELLED_DISCRIMINATOR};
use crate::{AccountMeta, DevelopmentConfig, Instruction, Pubkey, SdkError};

pub fn derive_trading_account(
    config: &DevelopmentConfig,
    trader: &Pubkey,
    challenge_id: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"acct", trader.as_ref(), &challenge_id.to_le_bytes()],
        config.lev_program_id(),
    )
}

pub fn derive_event_authority(config: &DevelopmentConfig) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"__event_authority"], config.lev_program_id())
}

pub fn build_cancel_pass(
    config: &DevelopmentConfig,
    trader: Pubkey,
    challenge_id: u64,
) -> Instruction {
    let (trading_account, _) = derive_trading_account(config, &trader, challenge_id);
    let (event_authority, _) = derive_event_authority(config);
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: vec![
            AccountMeta::new_readonly(trader, true),
            AccountMeta::new(trading_account, false),
            AccountMeta::new_readonly(event_authority, false),
            AccountMeta::new_readonly(*config.lev_program_id(), false),
        ],
        data: CANCEL_PASS_DISCRIMINATOR.to_vec(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassCancelled {
    pub account: Pubkey,
    pub phase: u8,
    pub time: i64,
}

pub fn decode_pass_cancelled_cpi(
    config: &DevelopmentConfig,
    emitting_program: &Pubkey,
    data: &[u8],
) -> Result<PassCancelled, SdkError> {
    if emitting_program != config.lev_program_id() {
        return Err(SdkError::WrongProgram);
    }
    if data.len() != 57 || data[..8] != EVENT_CPI_TAG || data[8..16] != PASS_CANCELLED_DISCRIMINATOR
    {
        return Err(SdkError::InvalidEvent);
    }
    let account = Pubkey::new_from_array(
        data[16..48]
            .try_into()
            .map_err(|_| SdkError::InvalidEvent)?,
    );
    let time = i64::from_le_bytes(
        data[49..57]
            .try_into()
            .map_err(|_| SdkError::InvalidEvent)?,
    );
    Ok(PassCancelled {
        account,
        phase: data[48],
        time,
    })
}

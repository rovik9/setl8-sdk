use crate::accounts::{read_array, AccountDecodeError};
use crate::Pubkey;
pub const TRADING_ACCOUNT_DISCRIMINATOR: [u8; 8] = [104, 138, 0, 69, 222, 142, 24, 121];
pub const TRADING_ACCOUNT_LEN: usize = 207;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradingAccount {
    pub trader: Pubkey,
    pub challenge_id: u64,
    pub size_s: u64,
    pub created_at: i64,
    pub b: i64,
    pub q_tally: i64,
    pub lock_until: i64,
    pub last_batch_time: i64,
    pub last_activity_pushed: i64,
    pub next_request_id: u64,
    pub seq: u64,
    pub journal_hash: [u8; 32],
    pub trades_closed: u32,
    pub ruleset_version: u16,
    pub status: u8,
    pub phase: u8,
    pub latch: u8,
    pub flat: u8,
    pub pass_pending: u8,
    pub vetoes: u8,
    pub bump: u8,
    pub tight_on: u8,
    pub held: u8,
    pub r: i64,
    pub g_peak: i64,
    pub l_level: i64,
    pub pass_requested_at: i64,
    pub pass_proposed_at: i64,
}
pub(crate) fn read_trading_account(data: &[u8]) -> Result<TradingAccount, AccountDecodeError> {
    Ok(TradingAccount {
        trader: Pubkey::new_from_array(read_array(data, 8)?),
        challenge_id: u64::from_le_bytes(read_array(data, 40)?),
        size_s: u64::from_le_bytes(read_array(data, 48)?),
        created_at: i64::from_le_bytes(read_array(data, 56)?),
        b: i64::from_le_bytes(read_array(data, 64)?),
        q_tally: i64::from_le_bytes(read_array(data, 72)?),
        lock_until: i64::from_le_bytes(read_array(data, 80)?),
        last_batch_time: i64::from_le_bytes(read_array(data, 88)?),
        last_activity_pushed: i64::from_le_bytes(read_array(data, 96)?),
        next_request_id: u64::from_le_bytes(read_array(data, 104)?),
        seq: u64::from_le_bytes(read_array(data, 112)?),
        journal_hash: read_array(data, 120)?,
        trades_closed: u32::from_le_bytes(read_array(data, 152)?),
        ruleset_version: u16::from_le_bytes(read_array(data, 156)?),
        status: u8::from_le_bytes(read_array(data, 158)?),
        phase: u8::from_le_bytes(read_array(data, 159)?),
        latch: u8::from_le_bytes(read_array(data, 160)?),
        flat: u8::from_le_bytes(read_array(data, 161)?),
        pass_pending: u8::from_le_bytes(read_array(data, 162)?),
        vetoes: u8::from_le_bytes(read_array(data, 163)?),
        bump: u8::from_le_bytes(read_array(data, 164)?),
        tight_on: u8::from_le_bytes(read_array(data, 165)?),
        held: u8::from_le_bytes(read_array(data, 166)?),
        r: i64::from_le_bytes(read_array(data, 167)?),
        g_peak: i64::from_le_bytes(read_array(data, 175)?),
        l_level: i64::from_le_bytes(read_array(data, 183)?),
        pass_requested_at: i64::from_le_bytes(read_array(data, 191)?),
        pass_proposed_at: i64::from_le_bytes(read_array(data, 199)?),
    })
}
pub const WALLET_PROFILE_DISCRIMINATOR: [u8; 8] = [9, 216, 26, 246, 37, 66, 29, 169];
pub const WALLET_PROFILE_LEN: usize = 56;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalletProfile {
    pub trader: Pubkey,
    pub next_challenge_id: u64,
    pub active_count: u8,
    pub bump: u8,
    pub banned: u8,
    pub held_count: u8,
    pub pad: [u8; 4],
}
pub(crate) fn read_wallet_profile(data: &[u8]) -> Result<WalletProfile, AccountDecodeError> {
    Ok(WalletProfile {
        trader: Pubkey::new_from_array(read_array(data, 8)?),
        next_challenge_id: u64::from_le_bytes(read_array(data, 40)?),
        active_count: u8::from_le_bytes(read_array(data, 48)?),
        bump: u8::from_le_bytes(read_array(data, 49)?),
        banned: u8::from_le_bytes(read_array(data, 50)?),
        held_count: u8::from_le_bytes(read_array(data, 51)?),
        pad: read_array(data, 52)?,
    })
}
pub const PASS_REQUESTED_DISCRIMINATOR: [u8; 8] = [206, 130, 251, 227, 33, 49, 9, 167];
pub const PASS_REQUESTED_LEN: usize = 113;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassRequested {
    pub account: Pubkey,
    pub phase: u8,
    pub amount: u64,
    pub b: i64,
    pub seq: u64,
    pub journal_hash: [u8; 32],
    pub time: i64,
}
pub(crate) fn read_pass_requested(data: &[u8]) -> Result<PassRequested, AccountDecodeError> {
    Ok(PassRequested {
        account: Pubkey::new_from_array(read_array(data, 16)?),
        phase: u8::from_le_bytes(read_array(data, 48)?),
        amount: u64::from_le_bytes(read_array(data, 49)?),
        b: i64::from_le_bytes(read_array(data, 57)?),
        seq: u64::from_le_bytes(read_array(data, 65)?),
        journal_hash: read_array(data, 73)?,
        time: i64::from_le_bytes(read_array(data, 105)?),
    })
}
pub const ACCOUNT_ABANDONED_DISCRIMINATOR: [u8; 8] = [214, 162, 207, 60, 170, 185, 219, 141];
pub const ACCOUNT_ABANDONED_LEN: usize = 88;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountAbandoned {
    pub account: Pubkey,
    pub trader: Pubkey,
    pub time: i64,
}
pub(crate) fn read_account_abandoned(data: &[u8]) -> Result<AccountAbandoned, AccountDecodeError> {
    Ok(AccountAbandoned {
        account: Pubkey::new_from_array(read_array(data, 16)?),
        trader: Pubkey::new_from_array(read_array(data, 48)?),
        time: i64::from_le_bytes(read_array(data, 80)?),
    })
}
pub const REQUEST_ADVANCE_DISCRIMINATOR: [u8; 8] = [30, 94, 222, 131, 223, 83, 0, 28];
pub const RELEASE_ACCOUNT_DISCRIMINATOR: [u8; 8] = [137, 165, 86, 11, 198, 211, 78, 15];
pub const CLOSE_ACCOUNT_DISCRIMINATOR: [u8; 8] = [125, 255, 149, 14, 110, 34, 72, 24];
pub const RELEASE_ACCOUNT_CU_LIMIT: u32 = 400000;

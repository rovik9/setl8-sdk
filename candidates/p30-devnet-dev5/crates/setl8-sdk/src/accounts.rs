use crate::lev::derive_trading_account;
use crate::lifecycle::derive_wallet_profile;
use crate::lifecycle_generated::{
    read_trading_account, read_wallet_profile, TradingAccount, WalletProfile,
    TRADING_ACCOUNT_DISCRIMINATOR, TRADING_ACCOUNT_LEN, WALLET_PROFILE_DISCRIMINATOR,
    WALLET_PROFILE_LEN,
};
use crate::{DevelopmentConfig, Pubkey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountDecodeError {
    WrongOwner,
    InvalidLength,
    InvalidDiscriminator,
    InvalidAddress,
    InvalidBump,
    InvalidFlag,
    UnknownStatus,
    UnknownPassState,
}

impl core::fmt::Display for AccountDecodeError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::WrongOwner => "account is not owned by the configured lev program",
            Self::InvalidLength => "account length does not match the pinned layout",
            Self::InvalidDiscriminator => "account discriminator does not match the pinned type",
            Self::InvalidAddress => "account address does not match its stored identity",
            Self::InvalidBump => "stored bump does not match the canonical PDA",
            Self::InvalidFlag => "stored flag must be zero or one",
            Self::UnknownStatus => "unknown TradingAccount status",
            Self::UnknownPassState => "unknown TradingAccount pass state",
        })
    }
}

impl std::error::Error for AccountDecodeError {}

pub(crate) fn read_array<const LENGTH: usize>(
    data: &[u8],
    offset: usize,
) -> Result<[u8; LENGTH], AccountDecodeError> {
    let end = offset
        .checked_add(LENGTH)
        .ok_or(AccountDecodeError::InvalidLength)?;
    data.get(offset..end)
        .ok_or(AccountDecodeError::InvalidLength)?
        .try_into()
        .map_err(|_| AccountDecodeError::InvalidLength)
}

fn check_header(
    config: &DevelopmentConfig,
    owner: &Pubkey,
    data: &[u8],
    length: usize,
    discriminator: &[u8; 8],
) -> Result<(), AccountDecodeError> {
    if owner != config.lev_program_id() {
        return Err(AccountDecodeError::WrongOwner);
    }
    if data.len() != length {
        return Err(AccountDecodeError::InvalidLength);
    }
    if read_array::<8>(data, 0)? != *discriminator {
        return Err(AccountDecodeError::InvalidDiscriminator);
    }
    Ok(())
}

pub fn decode_trading_account(
    config: &DevelopmentConfig,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<TradingAccount, AccountDecodeError> {
    check_header(
        config,
        owner,
        data,
        TRADING_ACCOUNT_LEN,
        &TRADING_ACCOUNT_DISCRIMINATOR,
    )?;
    let account = read_trading_account(data)?;
    let (expected_address, expected_bump) =
        derive_trading_account(config, &account.trader, account.challenge_id);
    if address != &expected_address {
        return Err(AccountDecodeError::InvalidAddress);
    }
    if account.bump != expected_bump {
        return Err(AccountDecodeError::InvalidBump);
    }
    if [account.latch, account.flat, account.tight_on, account.held]
        .iter()
        .any(|flag| *flag > 1)
    {
        return Err(AccountDecodeError::InvalidFlag);
    }
    if account.status > 3 {
        return Err(AccountDecodeError::UnknownStatus);
    }
    if account.pass_pending > 3 {
        return Err(AccountDecodeError::UnknownPassState);
    }
    Ok(account)
}

pub fn decode_wallet_profile(
    config: &DevelopmentConfig,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<WalletProfile, AccountDecodeError> {
    check_header(
        config,
        owner,
        data,
        WALLET_PROFILE_LEN,
        &WALLET_PROFILE_DISCRIMINATOR,
    )?;
    let account = read_wallet_profile(data)?;
    let (expected_address, expected_bump) = derive_wallet_profile(config, &account.trader);
    if address != &expected_address {
        return Err(AccountDecodeError::InvalidAddress);
    }
    if account.bump != expected_bump {
        return Err(AccountDecodeError::InvalidBump);
    }
    if account.banned > 1 {
        return Err(AccountDecodeError::InvalidFlag);
    }
    Ok(account)
}

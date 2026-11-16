use crate::extended_generated::*;
use crate::purchase::{derive_market, derive_ruleset, derive_vault_state, VaultBuildProfile};
use crate::wire::{DecodeError, Reader};
use crate::{derive_sector_config, DevelopmentConfig, Pubkey};

fn header<'data>(
    owner: &Pubkey,
    program: &Pubkey,
    data: &'data [u8],
    length: usize,
    discriminator: [u8; 8],
) -> Result<Reader<'data>, DecodeError> {
    if owner != program {
        return Err(DecodeError::WrongOwner);
    }
    if data.len() != length {
        return Err(DecodeError::InvalidLength);
    }
    let mut reader = Reader::new(data);
    if reader.array::<8>()? != discriminator {
        return Err(DecodeError::InvalidDiscriminator);
    }
    Ok(reader)
}

fn identity(address: &Pubkey, bump: u8, expected: (Pubkey, u8)) -> Result<(), DecodeError> {
    if address != &expected.0 {
        return Err(DecodeError::InvalidAddress);
    }
    if bump != expected.1 {
        return Err(DecodeError::InvalidBump);
    }
    Ok(())
}

pub fn decode_sector_config(
    config: &DevelopmentConfig,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<SectorConfig, DecodeError> {
    let mut reader = header(
        owner,
        config.lev_program_id(),
        data,
        270,
        SECTOR_CONFIG_DISCRIMINATOR,
    )?;
    let value = read_sector_config(&mut reader)?;
    reader.finish()?;
    identity(address, value.bump, derive_sector_config(config))?;
    if value.paused > 1 || value.vault_program != *config.vault_program_id() {
        return Err(DecodeError::InvalidValue);
    }
    Ok(value)
}

pub fn decode_ruleset(
    config: &DevelopmentConfig,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<RuleSet, DecodeError> {
    let mut reader = header(
        owner,
        config.lev_program_id(),
        data,
        552,
        RULE_SET_DISCRIMINATOR,
    )?;
    let value = read_rule_set(&mut reader)?;
    reader.finish()?;
    identity(address, value.bump, derive_ruleset(config, value.version))?;
    if value.tier_count == 0
        || value.tier_count > 10
        || value.ladder_len == 0
        || value.ladder_len > 5
    {
        return Err(DecodeError::InvalidValue);
    }
    Ok(value)
}

pub fn decode_market(
    config: &DevelopmentConfig,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<Market, DecodeError> {
    let mut reader = header(
        owner,
        config.lev_program_id(),
        data,
        128,
        MARKET_DISCRIMINATOR,
    )?;
    let value = read_market(&mut reader)?;
    reader.finish()?;
    identity(address, value.bump, derive_market(config, value.market_id))?;
    if value.class > 7 || value.status > 2 || value.session_count > 6 {
        return Err(DecodeError::InvalidValue);
    }
    Ok(value)
}

pub fn decode_vault_state(
    config: &DevelopmentConfig,
    profile: VaultBuildProfile,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<VaultState, DecodeError> {
    let mut reader = header(
        owner,
        config.vault_program_id(),
        data,
        290,
        VAULT_STATE_DISCRIMINATOR,
    )?;
    let value = read_vault_state(&mut reader)?;
    reader.finish()?;
    identity(address, value.bump, derive_vault_state(config, profile))?;
    Ok(value)
}

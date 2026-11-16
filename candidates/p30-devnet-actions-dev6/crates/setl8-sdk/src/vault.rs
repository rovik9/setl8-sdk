use crate::bindings::Wire;
use crate::bindings_vault::*;
use crate::wire::Reader;
use crate::{DecodeError, DevelopmentConfig, Pubkey};

pub fn derive_product_registry_for(config: &DevelopmentConfig, product: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"product_registry", product.as_ref()],
        config.vault_program_id(),
    )
}
pub fn derive_trader_state_for(
    config: &DevelopmentConfig,
    product: &Pubkey,
    trader: &Pubkey,
    challenge: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            b"trader_state",
            product.as_ref(),
            trader.as_ref(),
            &challenge.to_le_bytes(),
        ],
        config.vault_program_id(),
    )
}
pub fn derive_payout_claim(
    config: &DevelopmentConfig,
    trader_state: &Pubkey,
    request: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            b"payout_claim",
            trader_state.as_ref(),
            &request.to_le_bytes(),
        ],
        config.vault_program_id(),
    )
}
pub fn derive_bond_position(
    config: &DevelopmentConfig,
    depositor: &Pubkey,
    index: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"bond", depositor.as_ref(), &index.to_le_bytes()],
        config.vault_program_id(),
    )
}
pub fn derive_bond_cap_tracker(config: &DevelopmentConfig, depositor: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"bond_cap", depositor.as_ref()],
        config.vault_program_id(),
    )
}
pub fn derive_bond_claim(
    config: &DevelopmentConfig,
    depositor: &Pubkey,
    index: u64,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"bond_claim", depositor.as_ref(), &index.to_le_bytes()],
        config.vault_program_id(),
    )
}
pub fn derive_payout_tally(product: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"payout_tally"], product)
}
pub fn derive_associated_token_account(wallet: &Pubkey, mint: &Pubkey) -> (Pubkey, u8) {
    let token = solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
    let program = solana_pubkey::pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
    Pubkey::find_program_address(&[wallet.as_ref(), token.as_ref(), mint.as_ref()], &program)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultAccount {
    ProductRegistry(ProductRegistry),
    TraderState(TraderState),
    VaultState(VaultState),
    PayoutClaim(PayoutClaim),
    BondPosition(BondPosition),
    BondCapTracker(BondCapTracker),
}

pub fn decode_vault_account(
    config: &DevelopmentConfig,
    profile: crate::VaultBuildProfile,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<VaultAccount, DecodeError> {
    if owner != config.vault_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    let mut reader = Reader::new(data);
    let discriminator = reader.array::<8>()?;
    let (value, expected, bump, length, padding) = match discriminator {
        PRODUCT_REGISTRY_DISCRIMINATOR => {
            let value = ProductRegistry::read(&mut reader)?;
            if value.challenge_sizes.len() > 32
                || value.reset_price_bps.len() > 8
                || value.pause_reason > 2
            {
                return Err(DecodeError::InvalidValue);
            }
            let expected = derive_product_registry_for(config, &value.product_program_id);
            let bump = value.bump;
            (
                VaultAccount::ProductRegistry(value),
                expected,
                bump,
                621,
                true,
            )
        }
        TRADER_STATE_DISCRIMINATOR => {
            let value = TraderState::read(&mut reader)?;
            let expected = derive_trader_state_for(
                config,
                &value.product_program_id,
                &value.trader_wallet,
                value.challenge_id,
            );
            let bump = value.bump;
            (VaultAccount::TraderState(value), expected, bump, 115, false)
        }
        VAULT_STATE_DISCRIMINATOR => {
            let value = VaultState::read(&mut reader)?;
            let bump = value.bump;
            (
                VaultAccount::VaultState(value),
                crate::derive_vault_state(config, profile),
                bump,
                290,
                false,
            )
        }
        PAYOUT_CLAIM_DISCRIMINATOR => {
            let value = PayoutClaim::read(&mut reader)?;
            let expected = match value.kind {
                0 => derive_payout_claim(config, &value.trader_state, value.request_id),
                1 => derive_bond_claim(config, &value.trader_wallet, value.request_id),
                _ => return Err(DecodeError::InvalidValue),
            };
            let bump = value.bump;
            (VaultAccount::PayoutClaim(value), expected, bump, 138, false)
        }
        BOND_POSITION_DISCRIMINATOR => {
            let value = BondPosition::read(&mut reader)?;
            let expected = derive_bond_position(config, &value.depositor, value.deposit_index);
            let bump = value.bump;
            (
                VaultAccount::BondPosition(value),
                expected,
                bump,
                100,
                false,
            )
        }
        BOND_CAP_TRACKER_DISCRIMINATOR => {
            let value = BondCapTracker::read(&mut reader)?;
            let expected = derive_bond_cap_tracker(config, &value.depositor);
            let bump = value.bump;
            (
                VaultAccount::BondCapTracker(value),
                expected,
                bump,
                57,
                false,
            )
        }
        _ => return Err(DecodeError::InvalidDiscriminator),
    };
    if data.len() != length {
        return Err(DecodeError::InvalidLength);
    }
    if padding {
        let _ = reader.remaining();
    } else {
        reader.finish()?;
    }
    if address != &expected.0 {
        return Err(DecodeError::InvalidAddress);
    }
    if bump != expected.1 {
        return Err(DecodeError::InvalidBump);
    }
    Ok(value)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayoutTally {
    pub requested_count: u64,
    pub requested_total: u64,
}

pub fn decode_payout_tally(
    product: &Pubkey,
    address: &Pubkey,
    owner: &Pubkey,
    data: &[u8],
) -> Result<PayoutTally, DecodeError> {
    if owner != product {
        return Err(DecodeError::WrongOwner);
    }
    if address != &derive_payout_tally(product).0 {
        return Err(DecodeError::InvalidAddress);
    }
    let mut reader = Reader::new(data);
    if reader.array::<8>()? != *b"SL8TALLY" {
        return Err(DecodeError::InvalidDiscriminator);
    }
    if reader.u8()? != 1 {
        return Err(DecodeError::InvalidValue);
    }
    Ok(PayoutTally {
        requested_count: reader.u64()?,
        requested_total: reader.u64()?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityOutcome {
    Recorded,
    Throttled,
    Abandoned,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayoutOutcome {
    Paid,
    Abandoned,
}

pub fn decode_activity_outcome(
    config: &DevelopmentConfig,
    program: &Pubkey,
    data: &[u8],
) -> Result<ActivityOutcome, DecodeError> {
    if program != config.vault_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    match data {
        [0] => Ok(ActivityOutcome::Recorded),
        [1] => Ok(ActivityOutcome::Throttled),
        [2] => Ok(ActivityOutcome::Abandoned),
        _ => Err(DecodeError::InvalidValue),
    }
}
pub fn decode_payout_outcome(
    config: &DevelopmentConfig,
    program: &Pubkey,
    data: &[u8],
) -> Result<PayoutOutcome, DecodeError> {
    if program != config.vault_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    match data {
        [0] => Ok(PayoutOutcome::Paid),
        [1] => Ok(PayoutOutcome::Abandoned),
        _ => Err(DecodeError::InvalidValue),
    }
}

include!("vault_discriminators.rs");

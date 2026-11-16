use crate::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use crate::{Pubkey, SdkError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevelopmentConfig {
    genesis_hash: [u8; 32],
    lev_program_id: Pubkey,
    vault_program_id: Pubkey,
}

impl DevelopmentConfig {
    pub fn new(
        interface_id: &str,
        cluster: &str,
        genesis_hash: [u8; 32],
        lev_program_id: Pubkey,
        vault_program_id: Pubkey,
    ) -> Result<Self, SdkError> {
        let expected_lev: Pubkey = LEV_PROGRAM_ID
            .parse()
            .map_err(|_| SdkError::InvalidConfiguration)?;
        let expected_vault: Pubkey = VAULT_PROGRAM_ID
            .parse()
            .map_err(|_| SdkError::InvalidConfiguration)?;
        if interface_id != INTERFACE_ID
            || cluster != "localnet"
            || genesis_hash == [0; 32]
            || lev_program_id != expected_lev
            || vault_program_id != expected_vault
        {
            return Err(SdkError::InvalidConfiguration);
        }
        Ok(Self {
            genesis_hash,
            lev_program_id,
            vault_program_id,
        })
    }

    pub fn genesis_hash(&self) -> &[u8; 32] {
        &self.genesis_hash
    }

    pub fn lev_program_id(&self) -> &Pubkey {
        &self.lev_program_id
    }

    pub fn vault_program_id(&self) -> &Pubkey {
        &self.vault_program_id
    }
}

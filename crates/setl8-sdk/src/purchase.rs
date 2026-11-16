use crate::extended_generated::*;
use crate::lifecycle::*;
use crate::{
    derive_event_authority, derive_trading_account, AccountMeta, DevelopmentConfig, Instruction,
    Pubkey,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultBuildProfile {
    Default,
    Localnet,
}

pub fn derive_ruleset(config: &DevelopmentConfig, version: u16) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"ruleset", &version.to_le_bytes()],
        config.lev_program_id(),
    )
}

pub fn derive_market(config: &DevelopmentConfig, market_id: u16) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"market", &market_id.to_le_bytes()],
        config.lev_program_id(),
    )
}

pub fn derive_vault_state(config: &DevelopmentConfig, profile: VaultBuildProfile) -> (Pubkey, u8) {
    let (sl8, rov) = match profile {
        VaultBuildProfile::Default => (DEFAULT_SL8_ADMIN, DEFAULT_ROV_ADMIN),
        VaultBuildProfile::Localnet => (LOCALNET_SL8_ADMIN, LOCALNET_ROV_ADMIN),
    };
    Pubkey::find_program_address(
        &[b"vault_state", sl8.as_ref(), rov.as_ref()],
        config.vault_program_id(),
    )
}

pub fn derive_vault_pool(
    config: &DevelopmentConfig,
    profile: VaultBuildProfile,
    mint: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            b"pool",
            derive_vault_state(config, profile).0.as_ref(),
            mint.as_ref(),
        ],
        config.vault_program_id(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseAccounts {
    pub trader: Pubkey,
    pub next_challenge_id: u64,
    pub ruleset_version: u16,
    pub vault_build_profile: VaultBuildProfile,
    pub trader_token_account: Pubkey,
    pub mint: Pubkey,
    pub vault_sl8_token_account: Pubkey,
    pub fee_token_account: Pubkey,
}

fn purchase_accounts(
    config: &DevelopmentConfig,
    input: &PurchaseAccounts,
    previous: Option<u64>,
) -> Vec<AccountMeta> {
    let trader = input.trader;
    let mut accounts = vec![
        AccountMeta::new(trader, true),
        AccountMeta::new(trader, true),
        AccountMeta::new_readonly(derive_sector_config(config).0, false),
        AccountMeta::new_readonly(derive_ruleset(config, input.ruleset_version).0, false),
        AccountMeta::new(derive_wallet_profile(config, &trader).0, false),
    ];
    if let Some(challenge) = previous {
        accounts.push(AccountMeta::new(
            derive_trading_account(config, &trader, challenge).0,
            false,
        ));
    }
    accounts.extend([
        AccountMeta::new(
            derive_trading_account(config, &trader, input.next_challenge_id).0,
            false,
        ),
        AccountMeta::new_readonly(derive_sector_authority(config).0, false),
        AccountMeta::new_readonly(*config.vault_program_id(), false),
        AccountMeta::new(derive_product_registry(config).0, false),
        AccountMeta::new(
            derive_vault_trader_state(config, &trader, input.next_challenge_id).0,
            false,
        ),
    ]);
    if let Some(challenge) = previous {
        accounts.push(AccountMeta::new(
            derive_vault_trader_state(config, &trader, challenge).0,
            false,
        ));
    }
    accounts.extend([
        AccountMeta::new_readonly(
            derive_vault_state(config, input.vault_build_profile).0,
            false,
        ),
        AccountMeta::new(input.trader_token_account, false),
        AccountMeta::new_readonly(input.mint, false),
        AccountMeta::new(
            derive_vault_pool(config, input.vault_build_profile, &input.mint).0,
            false,
        ),
        AccountMeta::new(input.vault_sl8_token_account, false),
        AccountMeta::new(input.fee_token_account, false),
        AccountMeta::new_readonly(
            solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
            false,
        ),
        AccountMeta::new_readonly(
            solana_pubkey::pubkey!("11111111111111111111111111111111"),
            false,
        ),
        AccountMeta::new_readonly(derive_event_authority(config).0, false),
        AccountMeta::new_readonly(*config.lev_program_id(), false),
    ]);
    accounts
}

pub fn build_open_account(
    config: &DevelopmentConfig,
    accounts: &PurchaseAccounts,
    tier_index: u8,
) -> Instruction {
    let mut data = OPEN_ACCOUNT_DISCRIMINATOR.to_vec();
    data.push(tier_index);
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: purchase_accounts(config, accounts, None),
        data,
    }
}

pub fn build_reset_account(
    config: &DevelopmentConfig,
    accounts: &PurchaseAccounts,
    previous_challenge_id: u64,
) -> Instruction {
    let mut data = RESET_ACCOUNT_DISCRIMINATOR.to_vec();
    data.extend_from_slice(&previous_challenge_id.to_le_bytes());
    Instruction {
        program_id: *config.lev_program_id(),
        accounts: purchase_accounts(config, accounts, Some(previous_challenge_id)),
        data,
    }
}

fn purchase_plan(trader: Pubkey, instruction: Instruction) -> UnsignedInstructionPlan {
    let limit = crate::lifecycle_generated::RELEASE_ACCOUNT_CU_LIMIT;
    let mut data = vec![2];
    data.extend_from_slice(&limit.to_le_bytes());
    UnsignedInstructionPlan {
        instructions: vec![
            Instruction {
                program_id: solana_pubkey::pubkey!("ComputeBudget111111111111111111111111111111"),
                accounts: vec![],
                data,
            },
            instruction,
        ],
        required_signers: vec![trader],
        compute_unit_limit: limit,
    }
}

pub fn build_open_account_plan(
    config: &DevelopmentConfig,
    accounts: &PurchaseAccounts,
    tier_index: u8,
) -> UnsignedInstructionPlan {
    purchase_plan(
        accounts.trader,
        build_open_account(config, accounts, tier_index),
    )
}

pub fn build_reset_account_plan(
    config: &DevelopmentConfig,
    accounts: &PurchaseAccounts,
    previous_challenge_id: u64,
) -> UnsignedInstructionPlan {
    purchase_plan(
        accounts.trader,
        build_reset_account(config, accounts, previous_challenge_id),
    )
}

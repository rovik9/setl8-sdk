use crate::bindings::BindingOptions;
use crate::bindings_lev::{
    build_finalize_pass_instruction, FinalizePassAccounts, FinalizePassInstructionArgs,
};
use crate::bindings_vault::{
    build_settle_claims_instruction, SettleClaimsAccounts, SettleClaimsInstructionArgs, VaultState,
};
use crate::vault::{derive_associated_token_account, derive_payout_claim, derive_payout_tally};
use crate::*;

fn plan(instruction: Instruction, signer: Pubkey) -> UnsignedInstructionPlan {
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
        required_signers: vec![signer],
        compute_unit_limit: limit,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizePassInput {
    pub payer: Pubkey,
    pub trader: Pubkey,
    pub challenge_id: u64,
    pub next_request_id: u64,
    pub vault_build_profile: VaultBuildProfile,
}

pub fn build_finalize_pass_plan(
    config: &DevelopmentConfig,
    input: &FinalizePassInput,
) -> Result<UnsignedInstructionPlan, DecodeError> {
    let trader_state = derive_vault_trader_state(config, &input.trader, input.challenge_id).0;
    let accounts = FinalizePassAccounts {
        payer: input.payer,
        trading_account: derive_trading_account(config, &input.trader, input.challenge_id).0,
        config: derive_sector_config(config).0,
        payout_tally: derive_payout_tally(config.lev_program_id()).0,
        wallet: derive_wallet_profile(config, &input.trader).0,
        sector_authority: derive_sector_authority(config).0,
        vault_program: *config.vault_program_id(),
        product_registry: derive_product_registry(config).0,
        vault_trader_state: trader_state,
        vault_state: derive_vault_state(config, input.vault_build_profile).0,
        payout_claim: derive_payout_claim(config, &trader_state, input.next_request_id).0,
        system_program: solana_pubkey::pubkey!("11111111111111111111111111111111"),
        event_authority: derive_event_authority(config).0,
        program: *config.lev_program_id(),
    };
    Ok(plan(
        build_finalize_pass_instruction(
            config,
            &accounts,
            &FinalizePassInstructionArgs {},
            &BindingOptions::default(),
        )?,
        input.payer,
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementClaim {
    pub address: Pubkey,
    pub trader_wallet: Pubkey,
}

pub fn build_settle_claims_plan(
    config: &DevelopmentConfig,
    profile: VaultBuildProfile,
    caller: Pubkey,
    state: &VaultState,
    claims: &[SettlementClaim],
) -> Result<UnsignedInstructionPlan, DecodeError> {
    if claims.is_empty()
        || claims.len() > 6
        || claims.iter().enumerate().any(|(index, claim)| {
            claims[..index]
                .iter()
                .any(|previous| previous.address == claim.address)
        })
    {
        return Err(DecodeError::InvalidValue);
    }
    let accounts = SettleClaimsAccounts {
        caller,
        vault_state: derive_vault_state(config, profile).0,
        usdc_mint: state.usdc_mint,
        usdt_mint: state.usdt_mint,
        usdc_pool: state.usdc_pool,
        usdt_pool: state.usdt_pool,
        token_program: solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    };
    let remaining_accounts = claims
        .iter()
        .flat_map(|claim| {
            [
                AccountMeta::new(claim.address, false),
                AccountMeta::new(
                    derive_associated_token_account(&claim.trader_wallet, &state.usdc_mint).0,
                    false,
                ),
                AccountMeta::new(
                    derive_associated_token_account(&claim.trader_wallet, &state.usdt_mint).0,
                    false,
                ),
            ]
        })
        .collect();
    Ok(plan(
        build_settle_claims_instruction(
            config,
            &accounts,
            &SettleClaimsInstructionArgs {},
            &BindingOptions {
                remaining_accounts,
                ..BindingOptions::default()
            },
        )?,
        caller,
    ))
}

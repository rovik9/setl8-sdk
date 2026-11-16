use serde_json::{json, Value};
use setl8_sdk::bindings::BindingOptions;
use setl8_sdk::bindings_vault::*;
use setl8_sdk::{DevelopmentConfig, Instruction, Pubkey};
fn key(value: &Value) -> Pubkey {
    value.as_str().unwrap().parse().unwrap()
}
pub fn bond_cap_tracker(value: &BondCapTracker) -> Value {
    json!({"depositor": value.depositor.to_string(), "openPrincipalTotal": value.open_principal_total.to_string(), "nextDepositIndex": value.next_deposit_index.to_string(), "bump": value.bump.to_string()})
}
pub fn bond_position(value: &BondPosition) -> Value {
    json!({"depositor": value.depositor.to_string(), "depositIndex": value.deposit_index.to_string(), "mint": value.mint.to_string(), "principal": value.principal.to_string(), "term": bond_term(&value.term), "interestBps": value.interest_bps.to_string(), "createdAt": value.created_at.to_string(), "bump": value.bump.to_string()})
}
pub fn bond_term(value: &BondTerm) -> Value {
    json!(format!("{value:?}"))
}
pub fn challenge_size(value: &ChallengeSize) -> Value {
    json!({"size": value.size.to_string(), "cost": value.cost.to_string()})
}
pub fn payout_claim(value: &PayoutClaim) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "traderState": value.trader_state.to_string(), "productProgramId": value.product_program_id.to_string(), "requestId": value.request_id.to_string(), "owed": value.owed.to_string(), "createdInCycle": value.created_in_cycle.to_string(), "lastSettledCycle": value.last_settled_cycle.to_string(), "kind": value.kind.to_string(), "bump": value.bump.to_string()})
}
pub fn pool_side(value: &PoolSide) -> Value {
    json!(format!("{value:?}"))
}
pub fn product_registry(value: &ProductRegistry) -> Value {
    json!({"productProgramId": value.product_program_id.to_string(), "challengeSizes": value.challenge_sizes.iter().map(challenge_size).collect::<Vec<_>>(), "feeSplitBps": value.fee_split_bps.to_string(), "maxPayoutCount": value.max_payout_count.to_string(), "active": value.active, "totalRequestsEmitted": value.total_requests_emitted.to_string(), "resetPriceBps": value.reset_price_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "pauseReason": value.pause_reason.to_string(), "pausedSince": value.paused_since.to_string(), "totalPausedSecs": value.total_paused_secs.to_string(), "totalRequestedAmount": value.total_requested_amount.to_string(), "bump": value.bump.to_string()})
}
pub fn trader_state(value: &TraderState) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string(), "accountSize": value.account_size.to_string(), "payoutCount": value.payout_count.to_string(), "status": trader_status(&value.status), "lastActivityTimestamp": value.last_activity_timestamp.to_string(), "pausedSecsSnapshot": value.paused_secs_snapshot.to_string(), "resetUsed": value.reset_used, "bump": value.bump.to_string()})
}
pub fn trader_status(value: &TraderStatus) -> Value {
    json!(format!("{value:?}"))
}
pub fn vault_state(value: &VaultState) -> Value {
    json!({"usdcMint": value.usdc_mint.to_string(), "usdtMint": value.usdt_mint.to_string(), "usdcPool": value.usdc_pool.to_string(), "usdtPool": value.usdt_pool.to_string(), "sl8Wallet": value.sl8_wallet.to_string(), "usdcFloor": value.usdc_floor.to_string(), "usdtFloor": value.usdt_floor.to_string(), "floorUpdatedAt": value.floor_updated_at.to_string(), "openClaimsCount": value.open_claims_count.to_string(), "openClaimsTotal": value.open_claims_total.to_string(), "marketingWithdrawnUsdc": value.marketing_withdrawn_usdc.to_string(), "marketingWithdrawnUsdt": value.marketing_withdrawn_usdt.to_string(), "bondPrincipalOpenTotal": value.bond_principal_open_total.to_string(), "bondWithdrawalFeesRetained": value.bond_withdrawal_fees_retained.to_string(), "cycleId": value.cycle_id.to_string(), "cycleStartedAt": value.cycle_started_at.to_string(), "cycleActive": value.cycle_active, "cycleOwedSnapshot": value.cycle_owed_snapshot.to_string(), "cycleAvailableSnapshot": value.cycle_available_snapshot.to_string(), "cycleEligibleCount": value.cycle_eligible_count.to_string(), "cycleProcessedCount": value.cycle_processed_count.to_string(), "bump": value.bump.to_string()})
}
pub fn admin_withdraw_marketing_funds_instruction_args(
    value: &AdminWithdrawMarketingFundsInstructionArgs,
) -> Value {
    json!({"pool": pool_side(&value.pool), "amount": value.amount.to_string()})
}
pub fn begin_heartbeat_instruction_args(_value: &BeginHeartbeatInstructionArgs) -> Value {
    json!({})
}
pub fn deposit_bond_instruction_args(value: &DepositBondInstructionArgs) -> Value {
    json!({"depositIndex": value.deposit_index.to_string(), "principal": value.principal.to_string(), "term": bond_term(&value.term)})
}
pub fn deposit_fee_instruction_args(value: &DepositFeeInstructionArgs) -> Value {
    json!({"amount": value.amount.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string(), "traderWallet": value.trader_wallet.to_string(), "accountSize": value.account_size.to_string()})
}
pub fn deposit_reset_instruction_args(value: &DepositResetInstructionArgs) -> Value {
    json!({"amount": value.amount.to_string(), "traderWallet": value.trader_wallet.to_string(), "productProgramId": value.product_program_id.to_string(), "prevChallengeId": value.prev_challenge_id.to_string(), "newChallengeId": value.new_challenge_id.to_string(), "resetPhase": value.reset_phase.to_string()})
}
pub fn finalize_heartbeat_instruction_args(_value: &FinalizeHeartbeatInstructionArgs) -> Value {
    json!({})
}
pub fn flag_trader_failed_instruction_args(value: &FlagTraderFailedInstructionArgs) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string()})
}
pub fn init_vault_instruction_args(value: &InitVaultInstructionArgs) -> Value {
    json!({"usdcMint": value.usdc_mint.to_string(), "usdtMint": value.usdt_mint.to_string()})
}
pub fn mark_abandoned_instruction_args(value: &MarkAbandonedInstructionArgs) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string()})
}
pub fn pause_product_instruction_args(value: &PauseProductInstructionArgs) -> Value {
    json!({"productProgramId": value.product_program_id.to_string()})
}
pub fn reactivate_product_instruction_args(value: &ReactivateProductInstructionArgs) -> Value {
    json!({"productProgramId": value.product_program_id.to_string()})
}
pub fn reconcile_product_instruction_args(value: &ReconcileProductInstructionArgs) -> Value {
    json!({"productProgramId": value.product_program_id.to_string()})
}
pub fn record_activity_instruction_args(value: &RecordActivityInstructionArgs) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string()})
}
pub fn register_product_instruction_args(value: &RegisterProductInstructionArgs) -> Value {
    json!({"productProgramId": value.product_program_id.to_string(), "feeSplitBps": value.fee_split_bps.to_string(), "challengeSizes": value.challenge_sizes.iter().map(challenge_size).collect::<Vec<_>>(), "maxPayoutCount": value.max_payout_count.to_string(), "resetPriceBps": value.reset_price_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn request_bond_payout_instruction_args(value: &RequestBondPayoutInstructionArgs) -> Value {
    json!({"depositIndex": value.deposit_index.to_string()})
}
pub fn request_payout_instruction_args(value: &RequestPayoutInstructionArgs) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(), "amount": value.amount.to_string(), "productProgramId": value.product_program_id.to_string(), "challengeId": value.challenge_id.to_string(), "proposedRequestId": value.proposed_request_id.to_string()})
}
pub fn settle_claims_instruction_args(_value: &SettleClaimsInstructionArgs) -> Value {
    json!({})
}
pub fn update_product_config_instruction_args(value: &UpdateProductConfigInstructionArgs) -> Value {
    json!({"productProgramId": value.product_program_id.to_string(), "challengeSizes": value.challenge_sizes.iter().map(challenge_size).collect::<Vec<_>>(), "feeSplitBps": value.fee_split_bps.to_string(), "maxPayoutCount": value.max_payout_count.to_string(), "resetPriceBps": value.reset_price_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn instruction(
    config: &DevelopmentConfig,
    data: &[u8],
    accounts: &Value,
    options: &BindingOptions,
) -> Result<(String, Value, Instruction), setl8_sdk::DecodeError> {
    let decoded = decode_instruction(config, config.vault_program_id(), data)?;
    match decoded {
        DecodedInstruction::AdminWithdrawMarketingFunds(args) => {
            let accounts = AdminWithdrawMarketingFundsAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                vault_state: key(&accounts["vaultState"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                sl8_token_account: key(&accounts["sl8TokenAccount"]),
                token_program: key(&accounts["tokenProgram"]),
            };
            let instruction = build_admin_withdraw_marketing_funds_instruction(
                config, &accounts, &args, options,
            )?;
            Ok((
                "admin_withdraw_marketing_funds".to_string(),
                admin_withdraw_marketing_funds_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::BeginHeartbeat(args) => {
            let accounts = BeginHeartbeatAccounts {
                caller: key(&accounts["caller"]),
                vault_state: key(&accounts["vaultState"]),
                usdc_pool: key(&accounts["usdcPool"]),
                usdt_pool: key(&accounts["usdtPool"]),
            };
            let instruction = build_begin_heartbeat_instruction(config, &accounts, &args, options)?;
            Ok((
                "begin_heartbeat".to_string(),
                begin_heartbeat_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::DepositBond(args) => {
            let accounts = DepositBondAccounts {
                depositor: key(&accounts["depositor"]),
                vault_state: key(&accounts["vaultState"]),
                depositor_token_account: key(&accounts["depositorTokenAccount"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                sl8_token_account: key(&accounts["sl8TokenAccount"]),
                bond_position: key(&accounts["bondPosition"]),
                bond_cap_tracker: key(&accounts["bondCapTracker"]),
                token_program: key(&accounts["tokenProgram"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction = build_deposit_bond_instruction(config, &accounts, &args, options)?;
            Ok((
                "deposit_bond".to_string(),
                deposit_bond_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::DepositFee(args) => {
            let accounts = DepositFeeAccounts {
                sector_authority: key(&accounts["sectorAuthority"]),
                product_registry: key(&accounts["productRegistry"]),
                trader_state: key(&accounts["traderState"]),
                payer: key(&accounts["payer"]),
                system_program: key(&accounts["systemProgram"]),
                vault_state: key(&accounts["vaultState"]),
                trader: key(&accounts["trader"]),
                trader_token_account: key(&accounts["traderTokenAccount"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                sl8_token_account: key(&accounts["sl8TokenAccount"]),
                token_program: key(&accounts["tokenProgram"]),
            };
            let instruction = build_deposit_fee_instruction(config, &accounts, &args, options)?;
            Ok((
                "deposit_fee".to_string(),
                deposit_fee_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::DepositReset(args) => {
            let accounts = DepositResetAccounts {
                sector_authority: key(&accounts["sectorAuthority"]),
                product_registry: key(&accounts["productRegistry"]),
                prev_trader_state: key(&accounts["prevTraderState"]),
                new_trader_state: key(&accounts["newTraderState"]),
                payer: key(&accounts["payer"]),
                system_program: key(&accounts["systemProgram"]),
                vault_state: key(&accounts["vaultState"]),
                trader: key(&accounts["trader"]),
                trader_token_account: key(&accounts["traderTokenAccount"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                sl8_token_account: key(&accounts["sl8TokenAccount"]),
                token_program: key(&accounts["tokenProgram"]),
            };
            let instruction = build_deposit_reset_instruction(config, &accounts, &args, options)?;
            Ok((
                "deposit_reset".to_string(),
                deposit_reset_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::FinalizeHeartbeat(args) => {
            let accounts = FinalizeHeartbeatAccounts {
                caller: key(&accounts["caller"]),
                vault_state: key(&accounts["vaultState"]),
                usdc_pool: key(&accounts["usdcPool"]),
                usdt_pool: key(&accounts["usdtPool"]),
            };
            let instruction =
                build_finalize_heartbeat_instruction(config, &accounts, &args, options)?;
            Ok((
                "finalize_heartbeat".to_string(),
                finalize_heartbeat_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::FlagTraderFailed(args) => {
            let accounts = FlagTraderFailedAccounts {
                sector_authority: key(&accounts["sectorAuthority"]),
                product_registry: key(&accounts["productRegistry"]),
                trader_state: key(&accounts["traderState"]),
            };
            let instruction =
                build_flag_trader_failed_instruction(config, &accounts, &args, options)?;
            Ok((
                "flag_trader_failed".to_string(),
                flag_trader_failed_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::InitVault(args) => {
            let accounts = InitVaultAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                vault_state: key(&accounts["vaultState"]),
                usdc_mint: key(&accounts["usdcMint"]),
                usdt_mint: key(&accounts["usdtMint"]),
                usdc_pool: key(&accounts["usdcPool"]),
                usdt_pool: key(&accounts["usdtPool"]),
                token_program: key(&accounts["tokenProgram"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction = build_init_vault_instruction(config, &accounts, &args, options)?;
            Ok((
                "init_vault".to_string(),
                init_vault_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::MarkAbandoned(args) => {
            let accounts = MarkAbandonedAccounts {
                caller: key(&accounts["caller"]),
                product_registry: key(&accounts["productRegistry"]),
                trader_state: key(&accounts["traderState"]),
            };
            let instruction = build_mark_abandoned_instruction(config, &accounts, &args, options)?;
            Ok((
                "mark_abandoned".to_string(),
                mark_abandoned_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::PauseProduct(args) => {
            let accounts = PauseProductAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                product_registry: key(&accounts["productRegistry"]),
            };
            let instruction = build_pause_product_instruction(config, &accounts, &args, options)?;
            Ok((
                "pause_product".to_string(),
                pause_product_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ReactivateProduct(args) => {
            let accounts = ReactivateProductAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                product_registry: key(&accounts["productRegistry"]),
            };
            let instruction =
                build_reactivate_product_instruction(config, &accounts, &args, options)?;
            Ok((
                "reactivate_product".to_string(),
                reactivate_product_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ReconcileProduct(args) => {
            let accounts = ReconcileProductAccounts {
                caller: key(&accounts["caller"]),
                product_registry: key(&accounts["productRegistry"]),
                payout_tally: key(&accounts["payoutTally"]),
            };
            let instruction =
                build_reconcile_product_instruction(config, &accounts, &args, options)?;
            Ok((
                "reconcile_product".to_string(),
                reconcile_product_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RecordActivity(args) => {
            let accounts = RecordActivityAccounts {
                sector_authority: key(&accounts["sectorAuthority"]),
                product_registry: key(&accounts["productRegistry"]),
                trader_state: key(&accounts["traderState"]),
            };
            let instruction = build_record_activity_instruction(config, &accounts, &args, options)?;
            Ok((
                "record_activity".to_string(),
                record_activity_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RegisterProduct(args) => {
            let accounts = RegisterProductAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                product_registry: key(&accounts["productRegistry"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction =
                build_register_product_instruction(config, &accounts, &args, options)?;
            Ok((
                "register_product".to_string(),
                register_product_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RequestBondPayout(args) => {
            let accounts = RequestBondPayoutAccounts {
                depositor: key(&accounts["depositor"]),
                vault_state: key(&accounts["vaultState"]),
                bond_position: key(&accounts["bondPosition"]),
                bond_cap_tracker: key(&accounts["bondCapTracker"]),
                payout_claim: key(&accounts["payoutClaim"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction =
                build_request_bond_payout_instruction(config, &accounts, &args, options)?;
            Ok((
                "request_bond_payout".to_string(),
                request_bond_payout_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RequestPayout(args) => {
            let accounts = RequestPayoutAccounts {
                sector_authority: key(&accounts["sectorAuthority"]),
                product_registry: key(&accounts["productRegistry"]),
                trader_state: key(&accounts["traderState"]),
                vault_state: key(&accounts["vaultState"]),
                payout_claim: key(&accounts["payoutClaim"]),
                payer: key(&accounts["payer"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction = build_request_payout_instruction(config, &accounts, &args, options)?;
            Ok((
                "request_payout".to_string(),
                request_payout_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::SettleClaims(args) => {
            let accounts = SettleClaimsAccounts {
                caller: key(&accounts["caller"]),
                vault_state: key(&accounts["vaultState"]),
                usdc_mint: key(&accounts["usdcMint"]),
                usdt_mint: key(&accounts["usdtMint"]),
                usdc_pool: key(&accounts["usdcPool"]),
                usdt_pool: key(&accounts["usdtPool"]),
                token_program: key(&accounts["tokenProgram"]),
            };
            let instruction = build_settle_claims_instruction(config, &accounts, &args, options)?;
            Ok((
                "settle_claims".to_string(),
                settle_claims_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::UpdateProductConfig(args) => {
            let accounts = UpdateProductConfigAccounts {
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                product_registry: key(&accounts["productRegistry"]),
            };
            let instruction =
                build_update_product_config_instruction(config, &accounts, &args, options)?;
            Ok((
                "update_product_config".to_string(),
                update_product_config_instruction_args(&args),
                instruction,
            ))
        }
    }
}
pub fn account(value: &setl8_sdk::vault::VaultAccount) -> Value {
    match value {
        setl8_sdk::vault::VaultAccount::ProductRegistry(value) => {
            json!({"kind": "ProductRegistry", "value": product_registry(value)})
        }
        setl8_sdk::vault::VaultAccount::TraderState(value) => {
            json!({"kind": "TraderState", "value": trader_state(value)})
        }
        setl8_sdk::vault::VaultAccount::VaultState(value) => {
            json!({"kind": "VaultState", "value": vault_state(value)})
        }
        setl8_sdk::vault::VaultAccount::PayoutClaim(value) => {
            json!({"kind": "PayoutClaim", "value": payout_claim(value)})
        }
        setl8_sdk::vault::VaultAccount::BondPosition(value) => {
            json!({"kind": "BondPosition", "value": bond_position(value)})
        }
        setl8_sdk::vault::VaultAccount::BondCapTracker(value) => {
            json!({"kind": "BondCapTracker", "value": bond_cap_tracker(value)})
        }
    }
}

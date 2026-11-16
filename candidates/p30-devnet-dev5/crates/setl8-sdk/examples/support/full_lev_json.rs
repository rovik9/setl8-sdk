use serde_json::{json, Value};
use setl8_sdk::bindings::BindingOptions;
use setl8_sdk::bindings_lev::*;
use setl8_sdk::{DevelopmentConfig, Instruction, Pubkey};
fn key(value: &Value) -> Pubkey {
    value.as_str().unwrap().parse().unwrap()
}
fn hex(value: &[u8]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}
pub fn create_market_args(value: &CreateMarketArgs) -> Value {
    json!({"marketId": value.market_id.to_string(), "class": value.class.to_string(), "params": market_params(&value.params)})
}
pub fn init_config_args(value: &InitConfigArgs) -> Value {
    json!({"evaluator": value.evaluator.to_string(), "vaultProgram": value.vault_program.to_string(), "sl8Wallet": value.sl8_wallet.to_string(), "passDelaySecs": value.pass_delay_secs.to_string(), "maxPayoutPerWindow": value.max_payout_per_window.to_string(), "windowSecs": value.window_secs.to_string()})
}
pub fn market_params(value: &MarketParams) -> Value {
    json!({"status": value.status.to_string(), "feedId": hex(&value.feed_id), "maxAgeSecs": value.max_age_secs.to_string(), "qtyStep": value.qty_step.to_string(), "qtyMin": value.qty_min.to_string(), "maxNotionalUsd": value.max_notional_usd.to_string(), "sessionCount": value.session_count.to_string(), "sessions": value.sessions.iter().map(session).collect::<Vec<_>>(), "quoteConvMarket": value.quote_conv_market.to_string()})
}
pub fn rule_set_args(value: &RuleSetArgs) -> Value {
    json!({"version": value.version.to_string(), "feeBps": value.fee_bps.to_string(), "tierCount": value.tier_count.to_string(), "ladderLen": value.ladder_len.to_string(), "leverageX": value.leverage_x.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "holdingFeeE6": value.holding_fee_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "commissionE6": value.commission_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "tierSize": value.tier_size.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "tierCost": value.tier_cost.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "resetLadderBps": value.reset_ladder_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "spreadE6": value.spread_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn session(value: &Session) -> Value {
    json!({"startMin": value.start_min.to_string(), "endMin": value.end_min.to_string()})
}
pub fn update_market_args(value: &UpdateMarketArgs) -> Value {
    json!({"marketId": value.market_id.to_string(), "params": market_params(&value.params)})
}
pub fn ban_wallet_instruction_args(value: &BanWalletInstructionArgs) -> Value {
    json!({"trader": value.trader.to_string(), "evidenceHash": hex(&value.evidence_hash)})
}
pub fn cancel_pass_instruction_args(_value: &CancelPassInstructionArgs) -> Value {
    json!({})
}
pub fn close_account_instruction_args(_value: &CloseAccountInstructionArgs) -> Value {
    json!({})
}
pub fn confirm_pass_instruction_args(_value: &ConfirmPassInstructionArgs) -> Value {
    json!({})
}
pub fn create_market_instruction_args(value: &CreateMarketInstructionArgs) -> Value {
    json!({"args": create_market_args(&value.args)})
}
pub fn create_ruleset_instruction_args(value: &CreateRulesetInstructionArgs) -> Value {
    json!({"args": rule_set_args(&value.args)})
}
pub fn fail_for_violation_instruction_args(value: &FailForViolationInstructionArgs) -> Value {
    json!({"evidenceHash": hex(&value.evidence_hash)})
}
pub fn finalize_pass_instruction_args(_value: &FinalizePassInstructionArgs) -> Value {
    json!({})
}
pub fn hold_account_instruction_args(value: &HoldAccountInstructionArgs) -> Value {
    json!({"evidenceHash": hex(&value.evidence_hash)})
}
pub fn init_config_instruction_args(value: &InitConfigInstructionArgs) -> Value {
    json!({"args": init_config_args(&value.args)})
}
pub fn open_account_instruction_args(value: &OpenAccountInstructionArgs) -> Value {
    json!({"tierIndex": value.tier_index.to_string()})
}
pub fn post_journal_instruction_args(value: &PostJournalInstructionArgs) -> Value {
    json!({"batchBytes": hex(&value.batch_bytes)})
}
pub fn reject_pass_instruction_args(value: &RejectPassInstructionArgs) -> Value {
    json!({"reason": value.reason.to_string()})
}
pub fn release_account_instruction_args(_value: &ReleaseAccountInstructionArgs) -> Value {
    json!({})
}
pub fn release_hold_instruction_args(_value: &ReleaseHoldInstructionArgs) -> Value {
    json!({})
}
pub fn report_fail_instruction_args(value: &ReportFailInstructionArgs) -> Value {
    json!({"batchBytes": hex(&value.batch_bytes), "reason": value.reason.to_string()})
}
pub fn request_advance_instruction_args(_value: &RequestAdvanceInstructionArgs) -> Value {
    json!({})
}
pub fn reset_account_instruction_args(value: &ResetAccountInstructionArgs) -> Value {
    json!({"prevChallengeId": value.prev_challenge_id.to_string()})
}
pub fn set_evaluator_instruction_args(value: &SetEvaluatorInstructionArgs) -> Value {
    json!({"newKey": value.new_key.to_string()})
}
pub fn set_limits_instruction_args(value: &SetLimitsInstructionArgs) -> Value {
    json!({"passDelaySecs": value.pass_delay_secs.to_string(), "maxPayoutPerWindow": value.max_payout_per_window.to_string(), "windowSecs": value.window_secs.to_string()})
}
pub fn set_paused_instruction_args(value: &SetPausedInstructionArgs) -> Value {
    json!({"paused": value.paused})
}
pub fn touch_activity_instruction_args(_value: &TouchActivityInstructionArgs) -> Value {
    json!({})
}
pub fn unban_wallet_instruction_args(value: &UnbanWalletInstructionArgs) -> Value {
    json!({"trader": value.trader.to_string()})
}
pub fn update_market_instruction_args(value: &UpdateMarketInstructionArgs) -> Value {
    json!({"args": update_market_args(&value.args)})
}
pub fn veto_pass_instruction_args(_value: &VetoPassInstructionArgs) -> Value {
    json!({})
}
pub fn instruction(
    config: &DevelopmentConfig,
    data: &[u8],
    accounts: &Value,
    options: &BindingOptions,
) -> Result<(String, Value, Instruction), setl8_sdk::DecodeError> {
    let decoded = decode_instruction(config, config.lev_program_id(), data)?;
    match decoded {
        DecodedInstruction::BanWallet(args) => {
            let accounts = BanWalletAccounts {
                payer: key(&accounts["payer"]),
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                wallet: key(&accounts["wallet"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_ban_wallet_instruction(config, &accounts, &args, options)?;
            Ok((
                "ban_wallet".to_string(),
                ban_wallet_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::CancelPass(args) => {
            let accounts = CancelPassAccounts {
                trader: key(&accounts["trader"]),
                trading_account: key(&accounts["tradingAccount"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_cancel_pass_instruction(config, &accounts, &args, options)?;
            Ok((
                "cancel_pass".to_string(),
                cancel_pass_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::CloseAccount(args) => {
            let accounts = CloseAccountAccounts {
                trader: key(&accounts["trader"]),
                trading_account: key(&accounts["tradingAccount"]),
            };
            let instruction = build_close_account_instruction(config, &accounts, &args, options)?;
            Ok((
                "close_account".to_string(),
                close_account_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ConfirmPass(args) => {
            let accounts = ConfirmPassAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                config: key(&accounts["config"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_confirm_pass_instruction(config, &accounts, &args, options)?;
            Ok((
                "confirm_pass".to_string(),
                confirm_pass_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::CreateMarket(args) => {
            let accounts = CreateMarketAccounts {
                payer: key(&accounts["payer"]),
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                market: key(&accounts["market"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_create_market_instruction(config, &accounts, &args, options)?;
            Ok((
                "create_market".to_string(),
                create_market_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::CreateRuleset(args) => {
            let accounts = CreateRulesetAccounts {
                payer: key(&accounts["payer"]),
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                ruleset: key(&accounts["ruleset"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_create_ruleset_instruction(config, &accounts, &args, options)?;
            Ok((
                "create_ruleset".to_string(),
                create_ruleset_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::FailForViolation(args) => {
            let accounts = FailForViolationAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction =
                build_fail_for_violation_instruction(config, &accounts, &args, options)?;
            Ok((
                "fail_for_violation".to_string(),
                fail_for_violation_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::FinalizePass(args) => {
            let accounts = FinalizePassAccounts {
                payer: key(&accounts["payer"]),
                trading_account: key(&accounts["tradingAccount"]),
                config: key(&accounts["config"]),
                payout_tally: key(&accounts["payoutTally"]),
                wallet: key(&accounts["wallet"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                vault_state: key(&accounts["vaultState"]),
                payout_claim: key(&accounts["payoutClaim"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_finalize_pass_instruction(config, &accounts, &args, options)?;
            Ok((
                "finalize_pass".to_string(),
                finalize_pass_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::HoldAccount(args) => {
            let accounts = HoldAccountAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                config: key(&accounts["config"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_hold_account_instruction(config, &accounts, &args, options)?;
            Ok((
                "hold_account".to_string(),
                hold_account_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::InitConfig(args) => {
            let accounts = InitConfigAccounts {
                payer: key(&accounts["payer"]),
                sl8_admin: key(&accounts["sl8Admin"]),
                rov_admin: key(&accounts["rovAdmin"]),
                config: key(&accounts["config"]),
                payout_tally: key(&accounts["payoutTally"]),
                system_program: key(&accounts["systemProgram"]),
            };
            let instruction = build_init_config_instruction(config, &accounts, &args, options)?;
            Ok((
                "init_config".to_string(),
                init_config_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::OpenAccount(args) => {
            let accounts = OpenAccountAccounts {
                trader: key(&accounts["trader"]),
                payer: key(&accounts["payer"]),
                config: key(&accounts["config"]),
                ruleset: key(&accounts["ruleset"]),
                wallet: key(&accounts["wallet"]),
                trading_account: key(&accounts["tradingAccount"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                vault_state: key(&accounts["vaultState"]),
                trader_token_account: key(&accounts["traderTokenAccount"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                vault_sl8_token_account: key(&accounts["vaultSl8TokenAccount"]),
                fee_token_account: key(&accounts["feeTokenAccount"]),
                token_program: key(&accounts["tokenProgram"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_open_account_instruction(config, &accounts, &args, options)?;
            Ok((
                "open_account".to_string(),
                open_account_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::PostJournal(args) => {
            let accounts = PostJournalAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                config: key(&accounts["config"]),
                ruleset: key(&accounts["ruleset"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_post_journal_instruction(config, &accounts, &args, options)?;
            Ok((
                "post_journal".to_string(),
                post_journal_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RejectPass(args) => {
            let accounts = RejectPassAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                config: key(&accounts["config"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_reject_pass_instruction(config, &accounts, &args, options)?;
            Ok((
                "reject_pass".to_string(),
                reject_pass_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ReleaseAccount(args) => {
            let accounts = ReleaseAccountAccounts {
                trader: key(&accounts["trader"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                config: key(&accounts["config"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_release_account_instruction(config, &accounts, &args, options)?;
            Ok((
                "release_account".to_string(),
                release_account_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ReleaseHold(args) => {
            let accounts = ReleaseHoldAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_release_hold_instruction(config, &accounts, &args, options)?;
            Ok((
                "release_hold".to_string(),
                release_hold_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ReportFail(args) => {
            let accounts = ReportFailAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                config: key(&accounts["config"]),
                ruleset: key(&accounts["ruleset"]),
                wallet: key(&accounts["wallet"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_report_fail_instruction(config, &accounts, &args, options)?;
            Ok((
                "report_fail".to_string(),
                report_fail_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::RequestAdvance(args) => {
            let accounts = RequestAdvanceAccounts {
                trader: key(&accounts["trader"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                config: key(&accounts["config"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_request_advance_instruction(config, &accounts, &args, options)?;
            Ok((
                "request_advance".to_string(),
                request_advance_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::ResetAccount(args) => {
            let accounts = ResetAccountAccounts {
                trader: key(&accounts["trader"]),
                payer: key(&accounts["payer"]),
                config: key(&accounts["config"]),
                ruleset: key(&accounts["ruleset"]),
                wallet: key(&accounts["wallet"]),
                prev_trading_account: key(&accounts["prevTradingAccount"]),
                trading_account: key(&accounts["tradingAccount"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                prev_vault_trader_state: key(&accounts["prevVaultTraderState"]),
                vault_state: key(&accounts["vaultState"]),
                trader_token_account: key(&accounts["traderTokenAccount"]),
                mint: key(&accounts["mint"]),
                pool_token_account: key(&accounts["poolTokenAccount"]),
                vault_sl8_token_account: key(&accounts["vaultSl8TokenAccount"]),
                fee_token_account: key(&accounts["feeTokenAccount"]),
                token_program: key(&accounts["tokenProgram"]),
                system_program: key(&accounts["systemProgram"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_reset_account_instruction(config, &accounts, &args, options)?;
            Ok((
                "reset_account".to_string(),
                reset_account_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::SetEvaluator(args) => {
            let accounts = SetEvaluatorAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_set_evaluator_instruction(config, &accounts, &args, options)?;
            Ok((
                "set_evaluator".to_string(),
                set_evaluator_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::SetLimits(args) => {
            let accounts = SetLimitsAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_set_limits_instruction(config, &accounts, &args, options)?;
            Ok((
                "set_limits".to_string(),
                set_limits_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::SetPaused(args) => {
            let accounts = SetPausedAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_set_paused_instruction(config, &accounts, &args, options)?;
            Ok((
                "set_paused".to_string(),
                set_paused_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::TouchActivity(args) => {
            let accounts = TouchActivityAccounts {
                evaluator: key(&accounts["evaluator"]),
                trading_account: key(&accounts["tradingAccount"]),
                wallet: key(&accounts["wallet"]),
                config: key(&accounts["config"]),
                sector_authority: key(&accounts["sectorAuthority"]),
                vault_program: key(&accounts["vaultProgram"]),
                product_registry: key(&accounts["productRegistry"]),
                vault_trader_state: key(&accounts["vaultTraderState"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_touch_activity_instruction(config, &accounts, &args, options)?;
            Ok((
                "touch_activity".to_string(),
                touch_activity_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::UnbanWallet(args) => {
            let accounts = UnbanWalletAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                wallet: key(&accounts["wallet"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_unban_wallet_instruction(config, &accounts, &args, options)?;
            Ok((
                "unban_wallet".to_string(),
                unban_wallet_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::UpdateMarket(args) => {
            let accounts = UpdateMarketAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                market: key(&accounts["market"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_update_market_instruction(config, &accounts, &args, options)?;
            Ok((
                "update_market".to_string(),
                update_market_instruction_args(&args),
                instruction,
            ))
        }
        DecodedInstruction::VetoPass(args) => {
            let accounts = VetoPassAccounts {
                config: key(&accounts["config"]),
                admin_a: key(&accounts["adminA"]),
                admin_b: key(&accounts["adminB"]),
                trading_account: key(&accounts["tradingAccount"]),
                event_authority: key(&accounts["eventAuthority"]),
                program: key(&accounts["program"]),
            };
            let instruction = build_veto_pass_instruction(config, &accounts, &args, options)?;
            Ok((
                "veto_pass".to_string(),
                veto_pass_instruction_args(&args),
                instruction,
            ))
        }
    }
}

use serde_json::{json, Value};
use setl8_sdk::extended_generated::*;
fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}
pub fn session(value: &Session) -> Value {
    json!({"startMin": value.start_min.to_string(), "endMin": value.end_min.to_string()})
}
pub fn sector_config(value: &SectorConfig) -> Value {
    json!({"adminA": hex(value.admin_a.as_ref()), "adminB": hex(value.admin_b.as_ref()), "evaluator": hex(value.evaluator.as_ref()), "vaultProgram": hex(value.vault_program.as_ref()), "sl8Wallet": hex(value.sl8_wallet.as_ref()), "currentRuleset": value.current_ruleset.to_string(), "marketCount": value.market_count.to_string(), "paused": value.paused.to_string(), "bump": value.bump.to_string(), "passDelaySecs": value.pass_delay_secs.to_string(), "maxPayoutPerWindow": value.max_payout_per_window.to_string(), "windowSecs": value.window_secs.to_string(), "windowStart": value.window_start.to_string(), "windowTotal": value.window_total.to_string(), "reserved": hex(&value.reserved)})
}
pub fn rule_set(value: &RuleSet) -> Value {
    json!({"version": value.version.to_string(), "feeBps": value.fee_bps.to_string(), "tierCount": value.tier_count.to_string(), "ladderLen": value.ladder_len.to_string(), "leverageX": value.leverage_x.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "holdingFeeE6": value.holding_fee_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "commissionE6": value.commission_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "tierSize": value.tier_size.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "tierCost": value.tier_cost.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "resetLadderBps": value.reset_ladder_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "spreadE6": value.spread_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(), "bump": value.bump.to_string(), "reserved": hex(&value.reserved)})
}
pub fn market(value: &Market) -> Value {
    json!({"marketId": value.market_id.to_string(), "class": value.class.to_string(), "status": value.status.to_string(), "feedId": hex(&value.feed_id), "maxAgeSecs": value.max_age_secs.to_string(), "qtyStep": value.qty_step.to_string(), "qtyMin": value.qty_min.to_string(), "maxNotionalUsd": value.max_notional_usd.to_string(), "sessionCount": value.session_count.to_string(), "sessions": value.sessions.iter().map(session).collect::<Vec<_>>(), "quoteConvMarket": value.quote_conv_market.to_string(), "bump": value.bump.to_string(), "reserved": hex(&value.reserved)})
}
pub fn vault_state(value: &VaultState) -> Value {
    json!({"usdcMint": hex(value.usdc_mint.as_ref()), "usdtMint": hex(value.usdt_mint.as_ref()), "usdcPool": hex(value.usdc_pool.as_ref()), "usdtPool": hex(value.usdt_pool.as_ref()), "sl8Wallet": hex(value.sl8_wallet.as_ref()), "usdcFloor": value.usdc_floor.to_string(), "usdtFloor": value.usdt_floor.to_string(), "floorUpdatedAt": value.floor_updated_at.to_string(), "openClaimsCount": value.open_claims_count.to_string(), "openClaimsTotal": value.open_claims_total.to_string(), "marketingWithdrawnUsdc": value.marketing_withdrawn_usdc.to_string(), "marketingWithdrawnUsdt": value.marketing_withdrawn_usdt.to_string(), "bondPrincipalOpenTotal": value.bond_principal_open_total.to_string(), "bondWithdrawalFeesRetained": value.bond_withdrawal_fees_retained.to_string(), "cycleId": value.cycle_id.to_string(), "cycleStartedAt": value.cycle_started_at.to_string(), "cycleActive": value.cycle_active, "cycleOwedSnapshot": value.cycle_owed_snapshot.to_string(), "cycleAvailableSnapshot": value.cycle_available_snapshot.to_string(), "cycleEligibleCount": value.cycle_eligible_count.to_string(), "cycleProcessedCount": value.cycle_processed_count.to_string(), "bump": value.bump.to_string()})
}
pub fn account_abandoned(value: &AccountAbandoned) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "time": value.time.to_string()})
}
pub fn account_failed(value: &AccountFailed) -> Value {
    json!({"account": hex(value.account.as_ref()), "reason": value.reason.to_string(), "b": value.b.to_string(), "seq": value.seq.to_string(), "journalHash": hex(&value.journal_hash)})
}
pub fn account_held(value: &AccountHeld) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "evidenceHash": hex(&value.evidence_hash)})
}
pub fn account_reset(value: &AccountReset) -> Value {
    json!({"prevAccount": hex(value.prev_account.as_ref()), "account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "prevChallengeId": value.prev_challenge_id.to_string(), "challengeId": value.challenge_id.to_string(), "phase": value.phase.to_string(), "price": value.price.to_string(), "fee": value.fee.to_string(), "payoutCount": value.payout_count.to_string(), "time": value.time.to_string()})
}
pub fn evaluator_changed(value: &EvaluatorChanged) -> Value {
    json!({"old": hex(value.old.as_ref()), "new": hex(value.new.as_ref())})
}
pub fn event_log(value: &EventLog) -> Value {
    json!({"account": hex(value.account.as_ref()), "seq": value.seq.to_string(), "eventBytes": hex(&value.event_bytes), "proofBytes": hex(&value.proof_bytes)})
}
pub fn hold_released(value: &HoldReleased) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref())})
}
pub fn limits_changed(value: &LimitsChanged) -> Value {
    json!({"oldPassDelaySecs": value.old_pass_delay_secs.to_string(), "oldMaxPayoutPerWindow": value.old_max_payout_per_window.to_string(), "oldWindowSecs": value.old_window_secs.to_string(), "newPassDelaySecs": value.new_pass_delay_secs.to_string(), "newMaxPayoutPerWindow": value.new_max_payout_per_window.to_string(), "newWindowSecs": value.new_window_secs.to_string()})
}
pub fn market_created(value: &MarketCreated) -> Value {
    json!({"marketId": value.market_id.to_string(), "class": value.class.to_string(), "feedId": hex(&value.feed_id)})
}
pub fn market_feed_changed(value: &MarketFeedChanged) -> Value {
    json!({"marketId": value.market_id.to_string(), "oldFeed": hex(&value.old_feed), "newFeed": hex(&value.new_feed), "slot": value.slot.to_string()})
}
pub fn market_updated(value: &MarketUpdated) -> Value {
    json!({"marketId": value.market_id.to_string()})
}
pub fn opened(value: &Opened) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "challengeId": value.challenge_id.to_string(), "sizeS": value.size_s.to_string(), "tierIndex": value.tier_index.to_string(), "phase": value.phase.to_string(), "rulesetVersion": value.ruleset_version.to_string(), "genesisHash": hex(&value.genesis_hash), "time": value.time.to_string()})
}
pub fn pass_cancelled(value: &PassCancelled) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "time": value.time.to_string()})
}
pub fn pass_confirmed(value: &PassConfirmed) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "amount": value.amount.to_string(), "b": value.b.to_string(), "seq": value.seq.to_string(), "journalHash": hex(&value.journal_hash), "eligibleAt": value.eligible_at.to_string()})
}
pub fn pass_finalized(value: &PassFinalized) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "toPhase": value.to_phase.to_string(), "amount": value.amount.to_string(), "requestId": value.request_id.to_string(), "tallyCount": value.tally_count.to_string(), "tallyTotal": value.tally_total.to_string(), "windowTotal": value.window_total.to_string(), "time": value.time.to_string()})
}
pub fn pass_rejected(value: &PassRejected) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "reason": value.reason.to_string()})
}
pub fn pass_requested(value: &PassRequested) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "amount": value.amount.to_string(), "b": value.b.to_string(), "seq": value.seq.to_string(), "journalHash": hex(&value.journal_hash), "time": value.time.to_string()})
}
pub fn pass_vetoed(value: &PassVetoed) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "adminA": hex(value.admin_a.as_ref()), "adminB": hex(value.admin_b.as_ref()), "slot": value.slot.to_string()})
}
pub fn paused_changed(value: &PausedChanged) -> Value {
    json!({"paused": value.paused})
}
pub fn phase_advanced(value: &PhaseAdvanced) -> Value {
    json!({"account": hex(value.account.as_ref()), "fromPhase": value.from_phase.to_string(), "toPhase": value.to_phase.to_string(), "time": value.time.to_string()})
}
pub fn rule_set_created(value: &RuleSetCreated) -> Value {
    json!({"version": value.version.to_string()})
}
pub fn violation_fail(value: &ViolationFail) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "evidenceHash": hex(&value.evidence_hash)})
}
pub fn wallet_banned(value: &WalletBanned) -> Value {
    json!({"trader": hex(value.trader.as_ref()), "evidenceHash": hex(&value.evidence_hash)})
}
pub fn wallet_unbanned(value: &WalletUnbanned) -> Value {
    json!({"trader": hex(value.trader.as_ref())})
}
pub fn event(value: &LevEvent) -> Value {
    match value {
        LevEvent::AccountAbandoned(value) => {
            json!({"kind": "AccountAbandoned", "value": account_abandoned(value)})
        }
        LevEvent::AccountFailed(value) => {
            json!({"kind": "AccountFailed", "value": account_failed(value)})
        }
        LevEvent::AccountHeld(value) => {
            json!({"kind": "AccountHeld", "value": account_held(value)})
        }
        LevEvent::AccountReset(value) => {
            json!({"kind": "AccountReset", "value": account_reset(value)})
        }
        LevEvent::EvaluatorChanged(value) => {
            json!({"kind": "EvaluatorChanged", "value": evaluator_changed(value)})
        }
        LevEvent::EventLog(value) => json!({"kind": "EventLog", "value": event_log(value)}),
        LevEvent::HoldReleased(value) => {
            json!({"kind": "HoldReleased", "value": hold_released(value)})
        }
        LevEvent::LimitsChanged(value) => {
            json!({"kind": "LimitsChanged", "value": limits_changed(value)})
        }
        LevEvent::MarketCreated(value) => {
            json!({"kind": "MarketCreated", "value": market_created(value)})
        }
        LevEvent::MarketFeedChanged(value) => {
            json!({"kind": "MarketFeedChanged", "value": market_feed_changed(value)})
        }
        LevEvent::MarketUpdated(value) => {
            json!({"kind": "MarketUpdated", "value": market_updated(value)})
        }
        LevEvent::Opened(value) => json!({"kind": "Opened", "value": opened(value)}),
        LevEvent::PassCancelled(value) => {
            json!({"kind": "PassCancelled", "value": pass_cancelled(value)})
        }
        LevEvent::PassConfirmed(value) => {
            json!({"kind": "PassConfirmed", "value": pass_confirmed(value)})
        }
        LevEvent::PassFinalized(value) => {
            json!({"kind": "PassFinalized", "value": pass_finalized(value)})
        }
        LevEvent::PassRejected(value) => {
            json!({"kind": "PassRejected", "value": pass_rejected(value)})
        }
        LevEvent::PassRequested(value) => {
            json!({"kind": "PassRequested", "value": pass_requested(value)})
        }
        LevEvent::PassVetoed(value) => json!({"kind": "PassVetoed", "value": pass_vetoed(value)}),
        LevEvent::PausedChanged(value) => {
            json!({"kind": "PausedChanged", "value": paused_changed(value)})
        }
        LevEvent::PhaseAdvanced(value) => {
            json!({"kind": "PhaseAdvanced", "value": phase_advanced(value)})
        }
        LevEvent::RuleSetCreated(value) => {
            json!({"kind": "RuleSetCreated", "value": rule_set_created(value)})
        }
        LevEvent::ViolationFail(value) => {
            json!({"kind": "ViolationFail", "value": violation_fail(value)})
        }
        LevEvent::WalletBanned(value) => {
            json!({"kind": "WalletBanned", "value": wallet_banned(value)})
        }
        LevEvent::WalletUnbanned(value) => {
            json!({"kind": "WalletUnbanned", "value": wallet_unbanned(value)})
        }
    }
}

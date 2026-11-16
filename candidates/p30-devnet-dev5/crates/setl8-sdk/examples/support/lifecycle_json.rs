use serde_json::{json, Value};
use setl8_sdk::*;
fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}
pub fn trading_account(value: &TradingAccount) -> Value {
    json!({"trader": hex(value.trader.as_ref()), "challengeId": value.challenge_id.to_string(), "sizeS": value.size_s.to_string(), "createdAt": value.created_at.to_string(), "b": value.b.to_string(), "qTally": value.q_tally.to_string(), "lockUntil": value.lock_until.to_string(), "lastBatchTime": value.last_batch_time.to_string(), "lastActivityPushed": value.last_activity_pushed.to_string(), "nextRequestId": value.next_request_id.to_string(), "seq": value.seq.to_string(), "journalHash": hex(&value.journal_hash), "tradesClosed": value.trades_closed.to_string(), "rulesetVersion": value.ruleset_version.to_string(), "status": value.status.to_string(), "phase": value.phase.to_string(), "latch": value.latch.to_string(), "flat": value.flat.to_string(), "passPending": value.pass_pending.to_string(), "vetoes": value.vetoes.to_string(), "bump": value.bump.to_string(), "tightOn": value.tight_on.to_string(), "held": value.held.to_string(), "r": value.r.to_string(), "gPeak": value.g_peak.to_string(), "lLevel": value.l_level.to_string(), "passRequestedAt": value.pass_requested_at.to_string(), "passProposedAt": value.pass_proposed_at.to_string()})
}
pub fn wallet_profile(value: &WalletProfile) -> Value {
    json!({"trader": hex(value.trader.as_ref()), "nextChallengeId": value.next_challenge_id.to_string(), "activeCount": value.active_count.to_string(), "bump": value.bump.to_string(), "banned": value.banned.to_string(), "heldCount": value.held_count.to_string(), "pad": hex(&value.pad)})
}
pub fn pass_requested(value: &PassRequested) -> Value {
    json!({"account": hex(value.account.as_ref()), "phase": value.phase.to_string(), "amount": value.amount.to_string(), "b": value.b.to_string(), "seq": value.seq.to_string(), "journalHash": hex(&value.journal_hash), "time": value.time.to_string()})
}
pub fn account_abandoned(value: &AccountAbandoned) -> Value {
    json!({"account": hex(value.account.as_ref()), "trader": hex(value.trader.as_ref()), "time": value.time.to_string()})
}

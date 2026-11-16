use serde_json::{json, Value};
use setl8_sdk::journal::*;
fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}
pub fn event(value: &JournalEvent) -> Value {
    match value {
        JournalEvent::Fill {
            market,
            side,
            order_kind,
            qty,
            price_e12,
            time,
            avg_entry_after,
            margin,
            sl,
            tp,
            intent_id,
            proof,
        } => {
            json!({"type": "Fill", "market": market.to_string(), "side": side.as_u8().to_string(), "orderKind": order_kind.as_u8().to_string(), "qty": qty.to_string(), "priceE12": price_e12.to_string(), "time": time.to_string(), "avgEntryAfter": avg_entry_after.to_string(), "margin": margin.to_string(), "sl": sl.to_string(), "tp": tp.to_string(), "intentId": intent_id.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::Close {
            market,
            side,
            qty,
            entry_e12,
            exit_e12,
            time,
            timer_start,
            pnl,
            quick,
            credited,
            reason,
            intent_id,
            proof,
        } => {
            json!({"type": "Close", "market": market.to_string(), "side": side.as_u8().to_string(), "qty": qty.to_string(), "entryE12": entry_e12.to_string(), "exitE12": exit_e12.to_string(), "time": time.to_string(), "timerStart": timer_start.to_string(), "pnl": pnl.to_string(), "quick": quick, "credited": credited.to_string(), "reason": reason.as_u8().to_string(), "intentId": intent_id.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::Fee {
            kind,
            market,
            amount,
            time,
        } => {
            json!({"type": "Fee", "kind": kind.as_u8().to_string(), "market": market.to_string(), "amount": amount.to_string(), "time": time.to_string()})
        }
        JournalEvent::TightStart {
            time,
            p_open,
            r,
            l_start,
            g_peak,
            l_level,
            proof,
        } => {
            json!({"type": "TightStart", "time": time.to_string(), "pOpen": p_open.to_string(), "r": r.to_string(), "lStart": l_start.to_string(), "gPeak": g_peak.to_string(), "lLevel": l_level.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::FloorRaised {
            time,
            g_peak,
            l_level,
            proof,
        } => {
            json!({"type": "FloorRaised", "time": time.to_string(), "gPeak": g_peak.to_string(), "lLevel": l_level.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::TightEnd { time } => json!({"type": "TightEnd", "time": time.to_string()}),
        JournalEvent::Breach {
            time,
            l_level,
            b_after,
            proof,
        } => {
            json!({"type": "Breach", "time": time.to_string(), "lLevel": l_level.to_string(), "bAfter": b_after.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::Fail {
            time,
            reason,
            b_after,
            proof,
        } => {
            json!({"type": "Fail", "time": time.to_string(), "reason": reason.as_u8().to_string(), "bAfter": b_after.to_string(), "proof": proof.to_string()})
        }
        JournalEvent::Meta {
            time,
            flat,
            samples_hash,
            intents_hash,
            engine_version,
        } => {
            json!({"type": "Meta", "time": time.to_string(), "flat": flat, "samplesHash": hex(samples_hash), "intentsHash": hex(intents_hash), "engineVersion": engine_version.to_string()})
        }
    }
}
pub fn proof(value: &PriceProof) -> Value {
    json!({"source": value.source.to_string(), "feedId": hex(&value.feed_id), "timestampNs": value.timestamp_ns.to_string(), "quantizedValue": value.quantized_value.to_string(), "signedUpdate": hex(&value.signed_update)})
}
pub fn batch(value: &JournalBatch) -> Value {
    json!({"firstSeq": value.first_seq.to_string(), "prevHash": hex(&value.prev_hash), "events": value.events.iter().map(event).collect::<Vec<_>>(), "proofs": value.proofs.iter().map(proof).collect::<Vec<_>>()})
}

#[path = "support/journal_json.rs"]
mod journal_json;

use serde_json::{json, Value};
use setl8_sdk::journal::*;
use std::io::{self, Read};

fn bytes(value: &Value) -> Vec<u8> {
    let value = value.as_str().unwrap();
    (0..value.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&value[offset..offset + 2], 16).unwrap())
        .collect()
}
fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn evaluate(case: &Value) -> Option<Value> {
    let data = bytes(&case["bytes"]);
    let (normalized, encoded, hash) = match case["kind"].as_str().unwrap() {
        "event" => {
            let event = JournalEvent::decode(&data).ok()?;
            let hash = if case.get("hash").is_some() {
                let previous = bytes(&case["previous"]).try_into().unwrap();
                let seq = case["seq"].as_str().unwrap().parse().unwrap();
                let proof = case
                    .get("proof")
                    .map(|value| PriceProof::decode(&bytes(value)).unwrap());
                Some(hex(&next_hash(
                    &NativeSha256,
                    &previous,
                    seq,
                    &event,
                    proof.as_ref(),
                )
                .unwrap()))
            } else {
                None
            };
            (journal_json::event(&event), event.to_bytes(), hash)
        }
        "proof" => {
            let proof = PriceProof::decode(&data).ok()?;
            let hash = case
                .get("hash")
                .map(|_| hex(&proof_digest(&NativeSha256, &proof).unwrap()));
            (journal_json::proof(&proof), proof.to_bytes().unwrap(), hash)
        }
        "batch" => {
            let batch = JournalBatch::decode(&data).ok()?;
            (journal_json::batch(&batch), batch.to_bytes().unwrap(), None)
        }
        _ => unreachable!(),
    };
    Some(json!({"value": normalized, "bytes": hex(&encoded), "hash": hash}))
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    let output: Vec<Option<Value>> = cases.iter().map(evaluate).collect();
    println!("{}", serde_json::to_string(&output).unwrap());
}

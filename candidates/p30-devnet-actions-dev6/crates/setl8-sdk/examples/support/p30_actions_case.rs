#![allow(dead_code)]
use serde_json::{json, Value};
use setl8_sdk::{p30_actions::*, p30_devnet, AccountMeta, Instruction, Pubkey};
pub fn bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
pub fn key(s: &str) -> Pubkey {
    s.parse().unwrap()
}
pub fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap()
}
pub fn context(f: &Value) -> Context {
    Context::new(
        &reviewed_descriptor(),
        &p30_devnet::reviewed_descriptor(),
        key(text(&f["details"], "trader")),
        0,
        2500000000,
    )
    .unwrap()
}
pub fn record(r: &Value) -> AccountRecord {
    AccountRecord {
        address: key(text(r, "address")),
        owner: key(text(r, "owner")),
        data: bytes(text(r, "data")),
    }
}
pub fn snapshots(c: &Value) -> Snapshots {
    let s = &c["snapshots"];
    Snapshots {
        observed_slot: text(c, "observedSlot").parse().unwrap(),
        chain_time: text(c, "chainTime").parse().unwrap(),
        trading: record(&s["trading"]),
        wallet: record(&s["wallet"]),
        config: record(&s["config"]),
        ruleset: record(&s["ruleset"]),
        registry: record(&s["registry"]),
        vault: record(&s["vault"]),
        trader_state: record(&s["traderState"]),
    }
}
pub fn request(c: &Value) -> ActionRequest {
    use ActionKind::*;
    let kind = match text(c, "kind") {
        "post_journal" => PostJournal,
        "report_fail" => ReportFail,
        "request_advance" => RequestAdvance,
        "cancel_pass" => CancelPass,
        "confirm_pass" => ConfirmPass,
        "reject_pass" => RejectPass,
        "finalize_pass" => FinalizePass,
        "touch_activity" => TouchActivity,
        "release_account" => ReleaseAccount,
        "reconcile_product" => ReconcileProduct,
        "begin_heartbeat" => BeginHeartbeat,
        "settle_claims" => SettleClaims,
        "finalize_heartbeat" => FinalizeHeartbeat,
        _ => panic!("unknown fixture"),
    };
    ActionRequest {
        kind,
        batch_bytes: bytes(text(c, "batchHex")),
        markets: c["markets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as u16)
            .collect(),
        reason: c["reason"].as_u64().unwrap() as u8,
        claims: c["claims"].as_array().unwrap().iter().map(record).collect(),
    }
}
pub fn instruction(v: &Value) -> Instruction {
    Instruction {
        program_id: key(text(v, "program")),
        data: bytes(text(v, "data")),
        accounts: v["metas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| AccountMeta {
                pubkey: key(text(m, "pubkey")),
                is_signer: m["isSigner"].as_bool().unwrap(),
                is_writable: m["isWritable"].as_bool().unwrap(),
            })
            .collect(),
    }
}
pub fn evaluate(ctx: &Context, c: &Value) -> Value {
    let r = request(c);
    let s = snapshots(c);
    let actor = key(text(c, "actor"));
    let cu = c["cuLimit"].as_u64().unwrap() as u32;
    let p = ctx.prepare(&r, actor, &s, cu).unwrap();
    let tx = ctx.compile(&r, actor, &s, cu, [7; 32], None).unwrap();
    json!({"program":p.instruction.program_id.to_string(),"data":hex(&p.instruction.data),"metas":p.instruction.accounts.iter().map(|m|json!({"pubkey":m.pubkey.to_string(),"isSigner":m.is_signer,"isWritable":m.is_writable})).collect::<Vec<_>>(),"packetSize":tx.transaction_size,"packet":hex(&tx.unsigned_transaction)})
}
pub fn history(ctx: &Context, f: &Value, actual: Option<&Value>) -> SettlementEvidence {
    let c = f["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == "settle_claims")
        .unwrap();
    let r = actual.map(|a| &a["receipts"]["settle_claims"]);
    let queue = actual.map_or(text(f, "queueReceipt"), |a| text(a, "queueReceipt"));
    let queued = ctx
        .decode_queued_receipt(
            &key(&p30_devnet::reviewed_descriptor()["levProgramId"]),
            &bytes(queue),
            2,
            1,
        )
        .unwrap();
    let transfer = if let Some(a) = actual {
        instruction(&a["settlement"]["transfer"])
    } else {
        let d = p30_devnet::reviewed_descriptor();
        Instruction {
            program_id: key("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
            data: bytes("0c00c2eb0b0000000006"),
            accounts: [
                key(&d["usdcPool"]),
                key(&d["usdcMint"]),
                key(text(&f["details"], "usdcAta")),
                key(&d["vaultState"]),
            ]
            .into_iter()
            .map(|k| AccountMeta::new_readonly(k, false))
            .collect(),
        }
    };
    let outer = r.map_or(1, |r| r["outerIndex"].as_u64().unwrap() as u32);
    SettlementEvidence {
        provenance: ReceiptProvenance {
            signature: r.map_or([1; 64], |r| {
                bytes(text(&r["signatures"][0], "hex")).try_into().unwrap()
            }),
            slot: r.map_or(1, |r| text(r, "slot").parse().unwrap()),
            block_time: r.map_or(1793621995, |r| text(r, "blockTime").parse().unwrap()),
            raw_transaction_sha256: r.map_or([2; 32], |r| {
                bytes(text(r, "packetSha256")).try_into().unwrap()
            }),
            succeeded: true,
            finalized: true,
        },
        outer_index: outer,
        caller: key(text(c, "actor")),
        cycle_id: actual.is_none().then_some(1),
        queued,
        claim_before: actual.is_none().then(|| record(&f["claim"])),
        claim_after: None,
        settle_instruction: instruction(r.map_or(&c["expected"], |r| &r["outer"])),
        transfers: vec![TransferEvidence {
            instruction: transfer,
            outer_index: outer,
            stack_height: 2,
        }],
    }
}
pub fn normal_history(h: &SettlementHistory) -> Value {
    json!({"profileId":h.profile_id,"account":h.account.to_string(),"trader":h.trader.to_string(),"claim":h.claim.to_string(),"requestId":h.request_id.to_string(),"cycleId":h.cycle_id.map(|x|x.to_string()),"owedBefore":h.owed_before.to_string(),"owedAfter":h.owed_after.to_string(),"paidUsdc":h.paid_usdc.to_string(),"paidUsdt":h.paid_usdt.to_string(),"outcome":format!("{:?}",h.outcome),"signature":hex(&h.signature),"slot":h.slot.to_string(),"blockTime":h.block_time.to_string(),"rawTransactionSha256":hex(&h.raw_transaction_sha256),"outerIndex":h.outer_index})
}

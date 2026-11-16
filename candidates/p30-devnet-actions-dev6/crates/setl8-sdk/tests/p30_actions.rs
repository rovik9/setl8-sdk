#[path = "../examples/support/p30_actions_case.rs"]
mod support;
use serde_json::Value;
use setl8_sdk::{p30_actions::*, Pubkey};
use support::*;
fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/p30-actions-synthetic.json")).unwrap()
}
fn actual() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/p30-day2/normalized.json")).unwrap()
}
#[test]
fn source_actions_and_unsigned_packets() {
    let f = fixture();
    let ctx = context(&f);
    for c in f["cases"].as_array().unwrap() {
        let mut v = evaluate(&ctx, c);
        v.as_object_mut().unwrap().remove("packet");
        assert_eq!(v, c["expected"]);
        let r = request(c);
        let s = snapshots(c);
        let actor = key(text(c, "actor"));
        let cu = c["cuLimit"].as_u64().unwrap() as u32;
        let ix = ctx.prepare(&r, actor, &s, cu).unwrap().instruction;
        ctx.validate_instruction(&r, actor, &s, cu, &ix).unwrap();
        let mut bad = ix;
        bad.accounts[0].is_writable = !bad.accounts[0].is_writable;
        assert!(ctx.validate_instruction(&r, actor, &s, cu, &bad).is_err());
    }
}
#[test]
fn bounded_readers_and_fixed_descriptor() {
    let f = fixture();
    let ctx = context(&f);
    for k in reviewed_descriptor().keys() {
        let mut d = reviewed_descriptor();
        d.insert(k.clone(), "changed".into());
        assert!(Context::new(
            &d,
            &setl8_sdk::p30_devnet::reviewed_descriptor(),
            key(text(&f["details"], "trader")),
            0,
            2500000000
        )
        .is_err());
    }
    for name in ["claim", "tally", "btc"] {
        let r = record(&f[name]);
        for n in 0..=r.data.len() {
            if n == r.data.len() {
                continue;
            }
            let mut b = r.clone();
            b.data.truncate(n);
            assert!(match name {
                "claim" => ctx.decode_claim(&b).map(|_| ()),
                "tally" => ctx.decode_tally(&b).map(|_| ()),
                _ => ctx.decode_btc_market(&b).map(|_| ()),
            }
            .is_err());
        }
        let mut b = r.clone();
        b.data.push(0);
        assert!(match name {
            "claim" => ctx.decode_claim(&b).map(|_| ()),
            "tally" => ctx.decode_tally(&b).map(|_| ()),
            _ => ctx.decode_btc_market(&b).map(|_| ()),
        }
        .is_err());
    }
    assert_eq!(
        ctx.decode_claim(&record(&f["claim"])).unwrap().owed,
        200000000
    );
    assert_eq!(
        ctx.decode_tally(&record(&f["tally"])).unwrap(),
        (1, 200000000)
    );
    assert_eq!(
        ctx.decode_btc_market(&record(&f["btc"]))
            .unwrap()
            .max_age_secs,
        15
    );
}
#[test]
fn authority_state_batch_and_cycle_refusals() {
    let f = fixture();
    let ctx = context(&f);
    for c in f["cases"].as_array().unwrap() {
        let r = request(c);
        let s = snapshots(c);
        let actor = key(text(c, "actor"));
        let cu = c["cuLimit"].as_u64().unwrap() as u32;
        for n in [0, 1400001] {
            assert!(ctx.prepare(&r, actor, &s, n).is_err());
        }
        let mut bad = s.clone();
        bad.trading.owner = Pubkey::default();
        assert!(ctx.prepare(&r, actor, &bad, cu).is_err());
        if matches!(
            r.kind,
            ActionKind::PostJournal
                | ActionKind::ReportFail
                | ActionKind::ConfirmPass
                | ActionKind::RejectPass
                | ActionKind::TouchActivity
                | ActionKind::RequestAdvance
                | ActionKind::CancelPass
                | ActionKind::ReleaseAccount
        ) {
            assert!(ctx.prepare(&r, Pubkey::default(), &s, cu).is_err());
        }
        match r.kind {
            ActionKind::PostJournal | ActionKind::ReportFail => {
                let mut b = r.clone();
                b.batch_bytes[8] ^= 1;
                assert!(ctx.prepare(&b, actor, &s, cu).is_err());
            }
            ActionKind::CancelPass | ActionKind::FinalizePass => {
                bad = s.clone();
                bad.chain_time -= 1;
                assert!(ctx.prepare(&r, actor, &bad, cu).is_err());
            }
            ActionKind::SettleClaims => {
                let mut b = r.clone();
                b.claims = vec![];
                assert!(ctx.prepare(&b, actor, &s, cu).is_err());
                b.claims = vec![record(&f["unpaidClaim"])];
                assert!(ctx.prepare(&b, actor, &s, cu).is_err());
            }
            _ => {}
        }
    }
}
#[test]
fn distinct_settlement_outcomes_and_evidence_refusals() {
    let f = fixture();
    let ctx = context(&f);
    let mut e = history(&ctx, &f, None);
    assert_eq!(
        ctx.map_settlement_history(&e).unwrap().outcome,
        SettlementOutcome::ClosedPaid
    );
    e.claim_after = Some(record(&f["partialClaim"]));
    e.transfers[0].instruction.data[1..9].copy_from_slice(&100000000u64.to_le_bytes());
    assert_eq!(
        ctx.map_settlement_history(&e).unwrap().outcome,
        SettlementOutcome::Partial
    );
    e.claim_after = Some(record(&f["unpaidClaim"]));
    e.transfers.clear();
    assert_eq!(
        ctx.map_settlement_history(&e).unwrap().outcome,
        SettlementOutcome::ProcessedUnpaid
    );
    let base = history(&ctx, &f, None);
    for index in 0..12 {
        let mut e = base.clone();
        match index {
            0 => e.transfers.clear(),
            1 => e.provenance.finalized = false,
            2 => e.provenance.succeeded = false,
            3 => e.provenance.signature = [0; 64],
            4 => e.provenance.raw_transaction_sha256 = [0; 32],
            5 => e.transfers[0].outer_index += 1,
            6 => e.transfers[0].stack_height = 3,
            7 => e.transfers[0].instruction.data[9] = 9,
            8 => e.transfers[0].instruction.accounts[2].pubkey = Pubkey::default(),
            9 => e.queued.phase = 0,
            10 => e.queued.time = e.provenance.block_time + 1,
            _ => e.cycle_id = None,
        }
        if index == 11 {
            e.claim_after = Some(record(&f["partialClaim"]));
        }
        assert!(ctx.map_settlement_history(&e).is_err(), "{index}");
    }
}
#[test]
fn actual_archived_signatures_and_closed_history() {
    use ed25519_dalek::{PublicKey, Signature, Verifier};
    let f = fixture();
    let a = actual();
    let ctx = context(&f);
    for r in a["receipts"].as_object().unwrap().values() {
        let message = bytes(text(r, "messageHex"));
        for s in r["signatures"].as_array().unwrap() {
            PublicKey::from_bytes(key(text(s, "pubkey")).as_ref())
                .unwrap()
                .verify(
                    &message,
                    &Signature::from_bytes(&bytes(text(s, "hex"))).unwrap(),
                )
                .unwrap();
        }
    }
    let e = history(&ctx, &f, Some(&a));
    let h = ctx.map_settlement_history(&e).unwrap();
    assert_eq!(h.paid_usdc, 200000000);
    assert_eq!(h.slot, 517852840);
    assert_eq!(h.cycle_id, None);
    assert_eq!(h.outcome, SettlementOutcome::ClosedPaid);
    assert_eq!(h.claim.to_string(), a["claim"]);
    assert!(e.claim_before.is_none());
}

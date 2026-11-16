#[path = "../examples/support/p30_case.rs"]
mod support;
use serde_json::Value;
use setl8_sdk::{p30_devnet::*, *};
fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/p30-synthetic.json")).unwrap()
}
fn context() -> Context {
    Context::new(&reviewed_descriptor()).unwrap()
}
#[test]
fn descriptor_requires_every_exact_public_field_and_refuses_extras() {
    let good = reviewed_descriptor();
    for name in good.keys() {
        let mut d = good.clone();
        d.insert(name.clone(), "changed".into());
        assert!(Context::new(&d).is_err(), "{name}");
        let mut d = good.clone();
        d.remove(name);
        assert!(Context::new(&d).is_err(), "{name}");
    }
    let mut d = good.clone();
    d.insert("secretPath".into(), "refused".into());
    assert!(Context::new(&d).is_err());
    let mut d = good.clone();
    d.insert("levProgramId".into(), generated::LEV_PROGRAM_ID.into());
    assert!(Context::new(&d).is_err());
    assert!(Context::new(&good).is_ok());
}
#[test]
fn all_independent_purchase_records_and_receipts_match_every_field() {
    for c in fixtures()["cases"].as_array().unwrap() {
        let got = support::evaluate(c);
        assert_eq!(got["data"], c["data"]);
        assert_eq!(got["metas"], c["metas"]);
        assert_eq!(got["packetSize"], c["packetSize"]);
        assert_eq!(got["opened"], c["opened"]["expected"]);
        for (name, r) in c["records"].as_object().unwrap() {
            assert_eq!(got["records"][name], r["expected"], "{name}");
        }
    }
}
#[test]
fn every_account_rejects_truncation_trailing_owner_address_discriminator_and_bump() {
    let ctx = context();
    for c in fixtures()["cases"].as_array().unwrap() {
        for (name, r) in c["records"].as_object().unwrap() {
            let a = support::key(r["address"].as_str().unwrap());
            let o = support::key(r["owner"].as_str().unwrap());
            let b = support::bytes(r["data"].as_str().unwrap());
            for n in 0..b.len() {
                assert!(
                    support::decode(&ctx, name, &a, &o, &b[..n]).is_err(),
                    "{name}@{n}"
                );
            }
            let mut extra = b.clone();
            extra.push(0);
            assert!(support::decode(&ctx, name, &a, &o, &extra).is_err());
            assert!(support::decode(&ctx, name, &a, &Pubkey::default(), &b).is_err());
            assert!(support::decode(&ctx, name, &Pubkey::default(), &o, &b).is_err());
            let mut bad = b.clone();
            bad[0] ^= 1;
            assert!(support::decode(&ctx, name, &a, &o, &bad).is_err());
            let offset = match name.as_str() {
                "WalletProfile" => 49,
                "TradingAccount" => 164,
                "SectorConfig" => 173,
                "RuleSet" => 520,
                "ProductRegistry" => 118,
                "TraderState" => 114,
                "VaultState" => 289,
                _ => unreachable!(),
            };
            let mut bad = b.clone();
            bad[offset] ^= 1;
            assert!(
                support::decode(&ctx, name, &a, &o, &bad).is_err(),
                "{name} bump"
            );
        }
    }
}
#[test]
fn structural_flags_counts_product_and_deployment_identity_fail_closed() {
    let f = fixtures();
    let c = &f["cases"][0];
    let ctx = context();
    for (name, offset, value) in [
        ("WalletProfile", 50, 2),
        ("TradingAccount", 160, 2),
        ("TradingAccount", 158, 4),
        ("TradingAccount", 162, 4),
        ("TradingAccount", 159, 0),
        ("SectorConfig", 172, 2),
        ("SectorConfig", 8, 0),
        ("SectorConfig", 168, 2),
        ("RuleSet", 12, 0),
        ("RuleSet", 13, 6),
        ("ProductRegistry", 70, 2),
        ("ProductRegistry", 40, 255),
        ("ProductRegistry", 79, 255),
        ("ProductRegistry", 93, 3),
        ("ProductRegistry", 8, 0),
        ("TraderState", 96, 4),
        ("TraderState", 113, 2),
        ("TraderState", 40, 0),
        ("VaultState", 256, 2),
        ("VaultState", 8, 0),
        ("VaultState", 72, 0),
        ("VaultState", 136, 0),
    ] {
        let r = &c["records"][name];
        let mut b = support::bytes(r["data"].as_str().unwrap());
        b[offset] = value;
        assert!(
            support::decode(
                &ctx,
                name,
                &support::key(r["address"].as_str().unwrap()),
                &support::key(r["owner"].as_str().unwrap()),
                &b
            )
            .is_err(),
            "{name}@{offset}"
        );
    }
}
#[test]
fn exact_purchase_validation_rejects_privilege_mint_destination_program_and_payload_changes() {
    let f = fixtures();
    let input = support::input(&f["cases"][0]);
    let ctx = context();
    let ix = ctx.build_open_account(&input).unwrap();
    ctx.validate_purchase_instruction(&input, &ix).unwrap();
    for i in 0..ix.accounts.len() {
        let mut bad = ix.clone();
        bad.accounts[i].is_signer ^= true;
        assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
        let mut bad = ix.clone();
        bad.accounts[i].is_writable ^= true;
        assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
        let mut bad = ix.clone();
        bad.accounts[i].pubkey = Pubkey::new_from_array([42; 32]);
        assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
    }
    let mut bad = ix.clone();
    bad.accounts.pop();
    assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
    let mut bad = ix.clone();
    bad.data.push(0);
    assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
    let mut bad = ix.clone();
    bad.program_id = generated::LEV_PROGRAM_ID.parse().unwrap();
    assert!(ctx.validate_purchase_instruction(&input, &bad).is_err());
    let mut bad = input;
    bad.tier_index = 10;
    assert!(ctx.build_open_account(&bad).is_err());
}
#[test]
fn opened_receipts_require_origin_prefix_complete_bytes_and_exact_correlation() {
    let f = fixtures();
    let c = &f["cases"][0];
    let ctx = context();
    let d = reviewed_descriptor();
    let p = support::key(&d["levProgramId"]);
    let b = support::bytes(c["opened"]["data"].as_str().unwrap());
    let expected = support::receipt(c);
    for n in 0..b.len() {
        assert!(ctx.decode_opened_receipt(&p, &b[..n], &expected).is_err());
    }
    let mut bad = b.clone();
    bad.push(0);
    assert!(ctx.decode_opened_receipt(&p, &bad, &expected).is_err());
    assert!(ctx
        .decode_opened_receipt(&Pubkey::default(), &b, &expected)
        .is_err());
    for offset in [0, 8, 16, 48, 80, 88, 96, 97, 98, 100] {
        let mut bad = b.clone();
        bad[offset] ^= 1;
        assert!(
            ctx.decode_opened_receipt(&p, &bad, &expected).is_err(),
            "offset {offset}"
        );
    }
    let mut changed = expected;
    changed.size_s += 1;
    assert!(ctx.decode_opened_receipt(&p, &b, &changed).is_err());
    let mut changed = expected;
    changed.purchase.next_challenge_id += 1;
    assert!(ctx.decode_opened_receipt(&p, &b, &changed).is_err());
}
#[test]
fn purchase_compile_is_unsigned_legacy_with_budget_and_only_trader_signer() {
    let f = fixtures();
    let c = &f["cases"][0];
    let ctx = context();
    let input = support::input(c);
    for fee in [None, Some(0), Some(u64::MAX)] {
        let tx = ctx.compile_purchase(&input, [7; 32], fee).unwrap();
        assert_eq!(tx.format, transaction::TransactionFormat::Legacy);
        assert_eq!(tx.required_signers, vec![input.trader]);
        assert!(tx.transaction_size <= 1232);
        assert_eq!(tx.unsigned_transaction[0], 1);
        assert!(tx.unsigned_transaction[1..65].iter().all(|v| *v == 0));
        assert_eq!(tx.compute_unit_limit, 400000);
    }
    let plan = ctx.build_open_account_plan(&input).unwrap();
    assert_eq!(plan.instructions.len(), 2);
    assert_eq!(plan.required_signers, vec![input.trader]);
    assert_eq!(plan.instructions[0].data, vec![2, 128, 26, 6, 0]);
}
#[test]
fn historical_localnet_gate_still_rejects_devnet_and_new_ids() {
    let lev: Pubkey = generated::LEV_PROGRAM_ID.parse().unwrap();
    let vault: Pubkey = generated::VAULT_PROGRAM_ID.parse().unwrap();
    assert!(
        DevelopmentConfig::new(generated::INTERFACE_ID, "localnet", [7; 32], lev, vault).is_ok()
    );
    assert!(
        DevelopmentConfig::new(generated::INTERFACE_ID, "devnet", [7; 32], lev, vault).is_err()
    );
    let d = reviewed_descriptor();
    assert!(DevelopmentConfig::new(
        generated::INTERFACE_ID,
        "localnet",
        [7; 32],
        support::key(&d["levProgramId"]),
        support::key(&d["vaultProgramId"])
    )
    .is_err());
}

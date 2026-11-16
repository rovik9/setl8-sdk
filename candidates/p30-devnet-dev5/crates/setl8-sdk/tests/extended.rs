#[path = "../examples/support/extended_case.rs"]
mod extended_case;

use extended_case::*;
use serde_json::Value;
use setl8_sdk::*;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/extended.json")).unwrap()
}

#[test]
fn every_source_packed_record_matches_all_fields() {
    for case in fixtures()["cases"].as_array().unwrap() {
        let actual = evaluate(case);
        for (name, record) in case["records"].as_object().unwrap() {
            assert_eq!(actual["records"][name], record["expected"], "{name}");
        }
    }
}

#[test]
fn all_records_reject_every_truncation_trailing_bytes_and_wrong_identity() {
    let fixture = fixtures();
    let case = &fixture["cases"][0];
    for (name, record) in case["records"].as_object().unwrap() {
        let (owner, address) = identity(case, name);
        let original = bytes(&record["data"]);
        for length in 0..original.len() {
            assert!(
                decode_record(case, name, owner, address, &original[..length]).is_err(),
                "{name} truncated {length}"
            );
        }
        let mut data = original.clone();
        data.push(0);
        assert!(decode_record(case, name, owner, address, &data).is_err());
        assert!(decode_record(case, name, Pubkey::default(), address, &original).is_err());
        let mut data = original.clone();
        data[0] ^= 1;
        assert!(decode_record(case, name, owner, address, &data).is_err());
        if matches!(
            name.as_str(),
            "SectorConfig" | "RuleSet" | "Market" | "VaultState"
        ) {
            assert!(decode_record(case, name, owner, Pubkey::default(), &original).is_err());
        } else {
            let mut data = original.clone();
            data[8..16].fill(255);
            assert!(decode_record(case, name, owner, address, &data).is_err());
        }
    }
}

#[test]
fn malformed_counts_bumps_flags_and_vector_lengths_fail() {
    let fixture = fixtures();
    let case = &fixture["cases"][0];
    for (name, offset, value) in [
        ("SectorConfig", 172, 2),
        ("SectorConfig", 173, 0),
        ("RuleSet", 12, 0),
        ("RuleSet", 12, 11),
        ("RuleSet", 13, 0),
        ("RuleSet", 13, 6),
        ("RuleSet", 520, 0),
        ("Market", 10, 8),
        ("Market", 11, 3),
        ("Market", 70, 7),
        ("Market", 97, 0),
        ("VaultState", 256, 2),
        ("VaultState", 289, 0),
        ("PausedChanged", 16, 2),
    ] {
        let (owner, address) = identity(case, name);
        let mut data = bytes(&case["records"][name]["data"]);
        data[offset] = value;
        assert!(
            decode_record(case, name, owner, address, &data).is_err(),
            "{name}@{offset}"
        );
    }
    let (owner, address) = identity(case, "EventLog");
    let mut data = bytes(&case["records"]["EventLog"]["data"]);
    data[56..60].fill(255);
    assert!(decode_record(case, "EventLog", owner, address, &data).is_err());
}

#[test]
fn custom_errors_are_program_scoped_and_source_identical() {
    let config = config();
    for (program, document) in [
        (
            *config.lev_program_id(),
            include_str!("../../../fixtures/upstream/lev/idl.json"),
        ),
        (
            *config.vault_program_id(),
            include_str!("../../../fixtures/upstream/vault/idl.json"),
        ),
    ] {
        let idl: Value = serde_json::from_str(document).unwrap();
        for expected in idl["errors"].as_array().unwrap() {
            let actual =
                decode_program_error(&config, &program, expected["code"].as_u64().unwrap() as u32)
                    .unwrap();
            assert_eq!(actual.name, expected["name"].as_str().unwrap());
            assert_eq!(actual.message, expected["msg"].as_str().unwrap());
        }
        for unknown in [0, 5999, 6500, u32::MAX] {
            assert!(decode_program_error(&config, &program, unknown).is_none());
        }
    }
    assert!(decode_program_error(&config, &Pubkey::default(), 6000).is_none());
    assert_ne!(
        decode_program_error(&config, config.lev_program_id(), 6000),
        decode_program_error(&config, config.vault_program_id(), 6000)
    );
}

#[test]
fn vault_profile_is_explicit_and_purchase_payer_is_trader() {
    let config = config();
    assert_ne!(
        derive_vault_state(&config, VaultBuildProfile::Default),
        derive_vault_state(&config, VaultBuildProfile::Localnet)
    );
    for case in fixtures()["cases"].as_array().unwrap() {
        let actual = evaluate(case);
        for name in ["open_account", "reset_account"] {
            let accounts = actual["instructions"][name]["accounts"].as_array().unwrap();
            assert_eq!(accounts[0], accounts[1]);
            assert_eq!(accounts[0][1], true);
            assert_eq!(accounts[0][2], true);
        }
    }
}

#[test]
fn evaluator_metadata_is_preserved_and_malformed_inputs_are_rejected() {
    let config = config();
    let accounts = JournalInstructionAccounts {
        evaluator: Pubkey::new_from_array([8; 32]),
        trader: Pubkey::new_from_array([9; 32]),
        challenge_id: 0,
        ruleset_version: 1,
    };
    let source: Value =
        serde_json::from_str(include_str!("../vendor/journal-types/tests/vectors.json")).unwrap();
    let original = EvaluatorBatchInput {
        kind: JournalInstructionKind::PostJournal,
        batch_bytes: bytes(&source["batch3"]["bytes"]),
        markets: vec![3],
        cu_limit: 271000,
        tx_format: JournalTransactionFormat::V0Lookup,
    };
    let result = build_evaluator_batch_plan(&config, &accounts, &original).unwrap();
    assert_eq!(result.tx_format, original.tx_format);
    assert_eq!(result.plan.compute_unit_limit, 271000);
    assert_eq!(result.plan.required_signers, vec![accounts.evaluator]);
    for limit in [0, 1400001, u64::MAX] {
        let input = EvaluatorBatchInput {
            cu_limit: limit,
            ..original.clone()
        };
        assert!(build_evaluator_batch_plan(&config, &accounts, &input).is_err());
    }
    for markets in [vec![], vec![3, 3], vec![3, 2], (0..9).collect()] {
        let input = EvaluatorBatchInput {
            markets,
            ..original.clone()
        };
        assert!(build_evaluator_batch_plan(&config, &accounts, &input).is_err());
    }
    for length in 0..original.batch_bytes.len() {
        let input = EvaluatorBatchInput {
            batch_bytes: original.batch_bytes[..length].to_vec(),
            ..original.clone()
        };
        assert!(build_evaluator_batch_plan(&config, &accounts, &input).is_err());
    }
}

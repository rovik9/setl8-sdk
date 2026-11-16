#[path = "../examples/support/full_lev_json.rs"]
mod lev_json;
#[path = "../examples/support/full_vault_json.rs"]
mod vault_json;

use serde_json::{json, Value};
use setl8_sdk::bindings::{AdminApproval, BindingOptions};
use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::*;

fn config() -> DevelopmentConfig {
    DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap()
}
fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/full-bindings.json")).unwrap()
}
fn vault_fixtures() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/full-vault.json")).unwrap()
}
fn bytes(value: &Value) -> Vec<u8> {
    let value = value.as_str().unwrap();
    (0..value.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&value[offset..offset + 2], 16).unwrap())
        .collect()
}
fn key(value: &Value) -> Pubkey {
    value.as_str().unwrap().parse().unwrap()
}
fn options(case: &Value) -> BindingOptions {
    BindingOptions {
        admin_approval: match case["approval"].as_str().unwrap() {
            "adminA" => AdminApproval::AdminA,
            "adminB" => AdminApproval::AdminB,
            _ => AdminApproval::Both,
        },
        remaining_accounts: case["remaining"]
            .as_array()
            .unwrap()
            .iter()
            .map(|meta| AccountMeta {
                pubkey: key(&meta["pubkey"]),
                is_signer: meta["isSigner"].as_bool().unwrap(),
                is_writable: meta["isWritable"].as_bool().unwrap(),
            })
            .collect(),
    }
}
fn evaluate(
    case: &Value,
    data: &[u8],
    options: &BindingOptions,
) -> Result<(String, Value, Instruction), DecodeError> {
    if case["program"] == "lev" {
        lev_json::instruction(&config(), data, &case["accounts"], options)
    } else {
        vault_json::instruction(&config(), data, &case["accounts"], options)
    }
}

#[test]
fn all_43_instruction_bindings_match_independent_bytes_fields_and_metas() {
    for case in fixtures()["instructions"].as_array().unwrap() {
        let (name, args, instruction) =
            evaluate(case, &bytes(&case["data"]), &options(case)).unwrap();
        assert_eq!(name, case["name"].as_str().unwrap());
        assert_eq!(args, case["expectedArgs"]);
        assert_eq!(instruction.data, bytes(&case["data"]));
        assert_eq!(
            json!(instruction
                .accounts
                .iter()
                .map(|meta| json!([meta.pubkey.to_string(), meta.is_signer, meta.is_writable]))
                .collect::<Vec<_>>()),
            case["expectedMetas"]
        );
    }
}

#[test]
fn instruction_decoders_reject_truncation_trailing_and_unknown_discriminators() {
    let fixtures = fixtures();
    let mut seen = std::collections::BTreeSet::new();
    for case in fixtures["instructions"].as_array().unwrap() {
        if !seen.insert((case["program"].to_string(), case["name"].to_string())) {
            continue;
        }
        let original = bytes(&case["data"]);
        let options = options(case);
        for length in 0..original.len() {
            assert!(evaluate(case, &original[..length], &options).is_err());
        }
        let mut data = original.clone();
        data.push(0);
        assert!(evaluate(case, &data, &options).is_err());
        let mut data = original;
        data[..8].fill(255);
        assert!(evaluate(case, &data, &options).is_err());
    }
}

#[test]
fn handler_admin_requirements_override_idl_flags() {
    for case in fixtures()["instructions"].as_array().unwrap() {
        if case["program"] != "lev" || case["accounts"].get("adminA").is_none() {
            continue;
        }
        let either = case["name"] == "create_market"
            || case["name"] == "update_market"
            || (case["name"] == "set_paused" && case["args"]["paused"] == true);
        for mode in [
            AdminApproval::Both,
            AdminApproval::AdminA,
            AdminApproval::AdminB,
        ] {
            let mut options = options(case);
            options.admin_approval = mode;
            assert_eq!(
                evaluate(case, &bytes(&case["data"]), &options).is_ok(),
                either || mode == AdminApproval::Both
            );
        }
    }
}

#[test]
fn all_six_vault_accounts_validate_source_layout_and_identity() {
    let config = config();
    for fixture in vault_fixtures()["accounts"].as_array().unwrap() {
        let profile = if fixture["profile"] == "localnet" {
            VaultBuildProfile::Localnet
        } else {
            VaultBuildProfile::Default
        };
        let address = key(&fixture["address"]);
        let original = bytes(&fixture["data"]);
        let decoded = vault::decode_vault_account(
            &config,
            profile,
            &address,
            config.vault_program_id(),
            &original,
        )
        .unwrap();
        assert_eq!(vault_json::account(&decoded), fixture["expected"]);
        assert!(vault::decode_vault_account(
            &config,
            profile,
            &address,
            config.lev_program_id(),
            &original
        )
        .is_err());
        assert!(vault::decode_vault_account(
            &config,
            profile,
            &Pubkey::default(),
            config.vault_program_id(),
            &original
        )
        .is_err());
        for length in 0..original.len() {
            assert!(vault::decode_vault_account(
                &config,
                profile,
                &address,
                config.vault_program_id(),
                &original[..length]
            )
            .is_err());
        }
        let mut data = original;
        data.push(0);
        assert!(vault::decode_vault_account(
            &config,
            profile,
            &address,
            config.vault_program_id(),
            &data
        )
        .is_err());
    }
}

#[test]
fn shared_tally_and_return_values_preserve_source_semantics() {
    let config = config();
    let product = *config.lev_program_id();
    let address = vault::derive_payout_tally(&product).0;
    let mut data = b"SL8TALLY".to_vec();
    data.push(1);
    data.extend_from_slice(&u64::MAX.to_le_bytes());
    data.extend_from_slice(&u64::MAX.to_le_bytes());
    data.extend_from_slice(&[9; 10]);
    assert_eq!(
        vault::decode_payout_tally(&product, &address, &product, &data).unwrap(),
        vault::PayoutTally {
            requested_count: u64::MAX,
            requested_total: u64::MAX
        }
    );
    for length in 0..25 {
        assert!(vault::decode_payout_tally(&product, &address, &product, &data[..length]).is_err());
    }
    assert_eq!(
        vault::decode_payout_outcome(&config, config.vault_program_id(), &[0]).unwrap(),
        vault::PayoutOutcome::Paid
    );
    assert_eq!(
        vault::decode_activity_outcome(&config, config.vault_program_id(), &[2]).unwrap(),
        vault::ActivityOutcome::Abandoned
    );
    for bad in [vec![], vec![3], vec![0, 0]] {
        assert!(vault::decode_payout_outcome(&config, config.vault_program_id(), &bad).is_err());
        assert!(vault::decode_activity_outcome(&config, config.vault_program_id(), &bad).is_err());
    }
}

#[test]
fn malformed_vault_values_and_instruction_vector_bombs_are_rejected() {
    let fixtures = vault_fixtures();
    let config = config();
    for (kind, offset, value) in [
        ("TraderState", 96, 4),
        ("TraderState", 113, 2),
        ("BondPosition", 88, 2),
        ("PayoutClaim", 136, 2),
        ("VaultState", 256, 2),
        ("BondCapTracker", 56, 0),
    ] {
        let fixture = fixtures["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|fixture| fixture["kind"] == kind)
            .unwrap();
        let mut data = bytes(&fixture["data"]);
        data[offset] = value;
        let profile = if fixture["profile"] == "localnet" {
            VaultBuildProfile::Localnet
        } else {
            VaultBuildProfile::Default
        };
        assert!(vault::decode_vault_account(
            &config,
            profile,
            &key(&fixture["address"]),
            config.vault_program_id(),
            &data
        )
        .is_err());
    }
    let source = fixtures["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|fixture| fixture["kind"] == "ProductRegistry")
        .unwrap();
    let mut data = bytes(&source["data"]);
    data[40..44].fill(255);
    assert!(vault::decode_vault_account(
        &config,
        VaultBuildProfile::Default,
        &key(&source["address"]),
        config.vault_program_id(),
        &data
    )
    .is_err());
    let instructions = crate::fixtures();
    let source = instructions["instructions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|fixture| fixture["name"] == "post_journal")
        .unwrap();
    let mut data = bytes(&source["data"])[..8].to_vec();
    data.extend_from_slice(&8193u32.to_le_bytes());
    data.resize(12 + 8193, 0);
    assert!(bindings_lev::decode_instruction(&config, config.lev_program_id(), &data).is_err());
}

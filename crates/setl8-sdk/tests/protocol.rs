use ed25519_dalek::{PublicKey, Signature};
use serde_json::Value;
use setl8_sdk::generated::{
    CANCEL_PASS_DISCRIMINATOR, EVENT_CPI_TAG, INTERFACE_ID, LEV_PROGRAM_ID,
    PASS_CANCELLED_DISCRIMINATOR, VAULT_PROGRAM_ID,
};
use setl8_sdk::*;

fn hex_decode(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0);
    (0..text.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&text[offset..offset + 2], 16).unwrap())
        .collect()
}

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

fn example_order() -> OrderIntent {
    OrderIntent {
        kind: IntentKind::Limit,
        market: 0x0102,
        side: 1,
        qty: 0x1112131415161718,
        price_e12: 7,
        sl_e12: 8,
        tp_e12: 9,
        target_nonce: 0x0A0B0C0D,
        client_time: -5,
    }
}

#[test]
fn every_signed_upstream_order_round_trips_and_verifies_the_exact_message() {
    let source: Value =
        serde_json::from_str(include_str!("../../../fixtures/orders.json")).unwrap();
    let cases = source["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 17);
    for case in cases {
        let bytes = hex_decode(case["order"].as_str().unwrap());
        assert_eq!(
            encode_order(&decode_order(&bytes).unwrap())
                .unwrap()
                .as_slice(),
            bytes
        );
        let account: [u8; 32] = hex_decode(case["account"].as_str().unwrap())
            .try_into()
            .unwrap();
        let nonce: u32 = case["nonce"].as_str().unwrap().parse().unwrap();
        let message = signing_message(&account, nonce, &bytes).unwrap();
        let trader = PublicKey::from_bytes(&hex_decode(case["trader"].as_str().unwrap())).unwrap();
        let signature = Signature::from_bytes(&hex_decode(case["sig"].as_str().unwrap())).unwrap();
        assert!(
            trader.verify_strict(&message, &signature).is_ok(),
            "{}",
            case["name"]
        );
        for offset in [7, 40, 45] {
            let mut changed = message;
            changed[offset] ^= 1;
            assert!(trader.verify_strict(&changed, &signature).is_err());
        }
    }
}

#[test]
fn order_boundaries_and_signed_time_are_lossless_for_every_kind() {
    for kind in 0..=5 {
        for side in 0..=1 {
            for time in [i64::MIN, -1, 0, i64::MAX] {
                let order = OrderIntent {
                    kind: IntentKind::from_u8(kind).unwrap(),
                    market: u16::MAX,
                    side,
                    qty: u64::MAX,
                    price_e12: u64::MAX,
                    sl_e12: 0,
                    tp_e12: u64::MAX,
                    target_nonce: u32::MAX,
                    client_time: time,
                };
                let bytes = encode_order(&order).unwrap();
                assert_eq!(decode_order(&bytes).unwrap(), order);
                assert_eq!(&bytes[40..48], &time.to_le_bytes());
                assert_eq!(
                    signing_message(&[255; 32], u32::MAX, &bytes).unwrap().len(),
                    93
                );
            }
        }
    }
}

#[test]
fn every_invalid_kind_side_and_length_is_rejected() {
    let bytes = encode_order(&example_order()).unwrap();
    for kind in 6..=255 {
        let mut bad = bytes;
        bad[0] = kind;
        assert_eq!(decode_order(&bad), Err(SdkError::InvalidOrder));
        assert!(signing_message(&[1; 32], 1, &bad).is_err());
    }
    for side in 2..=255 {
        let mut bad = bytes;
        bad[3] = side;
        assert!(decode_order(&bad).is_err());
        assert!(encode_order(&OrderIntent {
            side,
            ..example_order()
        })
        .is_err());
    }
    for length in 0..48 {
        assert!(decode_order(&bytes[..length]).is_err());
    }
    assert!(decode_order(&[0; 49]).is_err());
    assert_eq!(
        signing_message(&[1; 32], 0, &bytes),
        Err(SdkError::ReservedNonce)
    );
}

#[test]
fn instruction_matches_source_checked_idl_accounts_and_flags() {
    let config = config();
    let trader = Pubkey::new_from_array([9; 32]);
    let instruction = build_cancel_pass(&config, trader, u64::MAX);
    let idl: Value =
        serde_json::from_str(include_str!("../../../fixtures/upstream/lev/idl.json")).unwrap();
    let definition = idl["instructions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|value| value["name"] == "cancel_pass")
        .unwrap();
    let expected_data: Vec<u8> = definition["discriminator"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap() as u8)
        .collect();
    assert_eq!(instruction.data, expected_data);
    assert_eq!(instruction.data, CANCEL_PASS_DISCRIMINATOR);
    assert_eq!(instruction.accounts.len(), 4);
    for (actual, expected) in instruction
        .accounts
        .iter()
        .zip(definition["accounts"].as_array().unwrap())
    {
        assert_eq!(
            actual.is_signer,
            expected["signer"].as_bool().unwrap_or(false)
        );
        assert_eq!(
            actual.is_writable,
            expected["writable"].as_bool().unwrap_or(false)
        );
    }
    let account = Pubkey::find_program_address(
        &[b"acct", trader.as_ref(), &u64::MAX.to_le_bytes()],
        config.lev_program_id(),
    );
    assert_eq!(derive_trading_account(&config, &trader, u64::MAX), account);
    let event = Pubkey::find_program_address(&[b"__event_authority"], config.lev_program_id());
    assert_eq!(
        instruction
            .accounts
            .iter()
            .map(|meta| meta.pubkey)
            .collect::<Vec<_>>(),
        vec![trader, account.0, event.0, *config.lev_program_id()]
    );
}

fn event_bytes(time: i64) -> Vec<u8> {
    [
        EVENT_CPI_TAG.as_slice(),
        PASS_CANCELLED_DISCRIMINATOR.as_slice(),
        &[8; 32],
        &[5],
        &time.to_le_bytes(),
    ]
    .concat()
}

#[test]
fn event_cpi_decodes_signed_time_and_rejects_logs_wrong_program_tags_and_lengths() {
    let config = config();
    for time in [i64::MIN, -1, 0, i64::MAX] {
        let data = event_bytes(time);
        assert_eq!(
            decode_pass_cancelled_cpi(&config, config.lev_program_id(), &data).unwrap(),
            PassCancelled {
                account: Pubkey::new_from_array([8; 32]),
                phase: 5,
                time
            }
        );
        for length in 0..57 {
            assert!(
                decode_pass_cancelled_cpi(&config, config.lev_program_id(), &data[..length])
                    .is_err()
            );
        }
        assert!(decode_pass_cancelled_cpi(
            &config,
            config.lev_program_id(),
            &[data.clone(), vec![0]].concat()
        )
        .is_err());
        assert!(decode_pass_cancelled_cpi(&config, config.vault_program_id(), &data).is_err());
        assert!(decode_pass_cancelled_cpi(&config, config.lev_program_id(), &data[8..]).is_err());
        for offset in 0..16 {
            let mut changed = data.clone();
            changed[offset] ^= 1;
            assert!(decode_pass_cancelled_cpi(&config, config.lev_program_id(), &changed).is_err());
        }
    }
}

#[test]
fn configuration_rejects_unknown_interfaces_ids_missing_identity_and_deployed_clusters() {
    let lev = LEV_PROGRAM_ID.parse().unwrap();
    let vault = VAULT_PROGRAM_ID.parse().unwrap();
    for cluster in ["", "devnet", "mainnet-beta"] {
        assert!(DevelopmentConfig::new(INTERFACE_ID, cluster, [7; 32], lev, vault).is_err());
    }
    assert!(DevelopmentConfig::new("v2", "localnet", [7; 32], lev, vault).is_err());
    assert!(DevelopmentConfig::new(INTERFACE_ID, "localnet", [0; 32], lev, vault).is_err());
    assert!(DevelopmentConfig::new(INTERFACE_ID, "localnet", [7; 32], vault, lev).is_err());
    assert_eq!(config().genesis_hash(), &[7; 32]);
}

#[path = "../examples/support/lifecycle_json.rs"]
mod lifecycle_json;

use serde_json::Value;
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

fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/lifecycle.json")).unwrap()
}

fn bytes(value: &Value) -> Vec<u8> {
    let text = value.as_str().unwrap();
    (0..text.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&text[offset..offset + 2], 16).unwrap())
        .collect()
}

fn address(case: &Value, name: &str) -> Pubkey {
    case["pdas"][name]["address"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn all_independently_packed_accounts_and_events_decode_without_integer_loss() {
    let config = config();
    for case in vectors()["cases"].as_array().unwrap() {
        let trading = decode_trading_account(
            &config,
            &address(case, "tradingAccount"),
            config.lev_program_id(),
            &bytes(&case["tradingAccount"]["data"]),
        )
        .unwrap();
        assert_eq!(
            lifecycle_json::trading_account(&trading),
            case["tradingAccount"]["expected"]
        );
        let wallet = decode_wallet_profile(
            &config,
            &address(case, "wallet"),
            config.lev_program_id(),
            &bytes(&case["walletProfile"]["data"]),
        )
        .unwrap();
        assert_eq!(
            lifecycle_json::wallet_profile(&wallet),
            case["walletProfile"]["expected"]
        );
        let requested = decode_pass_requested_cpi(
            &config,
            config.lev_program_id(),
            &bytes(&case["passRequested"]["data"]),
        )
        .unwrap();
        assert_eq!(
            lifecycle_json::pass_requested(&requested),
            case["passRequested"]["expected"]
        );
        let abandoned = decode_account_abandoned_cpi(
            &config,
            config.lev_program_id(),
            &bytes(&case["accountAbandoned"]["data"]),
        )
        .unwrap();
        assert_eq!(
            lifecycle_json::account_abandoned(&abandoned),
            case["accountAbandoned"]["expected"]
        );
    }
}

#[test]
fn stored_accounts_require_correct_owner_size_discriminator_address_and_bump() {
    let config = config();
    let vectors = vectors();
    let case = &vectors["cases"][0];
    for (name, address_name, bump_offset) in [
        ("tradingAccount", "tradingAccount", 164),
        ("walletProfile", "wallet", 49),
    ] {
        let data = bytes(&case[name]["data"]);
        let key = address(case, address_name);
        let decode = |key: &Pubkey, owner: &Pubkey, data: &[u8]| {
            if name == "tradingAccount" {
                decode_trading_account(&config, key, owner, data).map(|_| ())
            } else {
                decode_wallet_profile(&config, key, owner, data).map(|_| ())
            }
        };
        assert_eq!(
            decode(&key, config.vault_program_id(), &data),
            Err(AccountDecodeError::WrongOwner)
        );
        assert_eq!(
            decode(config.vault_program_id(), config.lev_program_id(), &data),
            Err(AccountDecodeError::InvalidAddress)
        );
        for length in 0..data.len() {
            assert_eq!(
                decode(&key, config.lev_program_id(), &data[..length]),
                Err(AccountDecodeError::InvalidLength)
            );
        }
        assert_eq!(
            decode(
                &key,
                config.lev_program_id(),
                &[data.clone(), vec![0]].concat()
            ),
            Err(AccountDecodeError::InvalidLength)
        );
        for offset in 0..8 {
            let mut changed = data.clone();
            changed[offset] ^= 1;
            assert_eq!(
                decode(&key, config.lev_program_id(), &changed),
                Err(AccountDecodeError::InvalidDiscriminator)
            );
        }
        let mut changed = data.clone();
        changed[bump_offset] ^= 1;
        assert_eq!(
            decode(&key, config.lev_program_id(), &changed),
            Err(AccountDecodeError::InvalidBump)
        );
        let mut changed = data.clone();
        changed[8] ^= 1;
        assert_eq!(
            decode(&key, config.lev_program_id(), &changed),
            Err(AccountDecodeError::InvalidAddress)
        );
    }
}

#[test]
fn flags_and_unknown_states_are_rejected_but_violation_state_three_is_supported() {
    let config = config();
    let vectors = vectors();
    let case = &vectors["cases"][0];
    let data = bytes(&case["tradingAccount"]["data"]);
    let key = address(case, "tradingAccount");
    for offset in [160, 161, 165, 166] {
        for invalid in 2..=255 {
            let mut changed = data.clone();
            changed[offset] = invalid;
            assert_eq!(
                decode_trading_account(&config, &key, config.lev_program_id(), &changed),
                Err(AccountDecodeError::InvalidFlag)
            );
        }
    }
    for (offset, expected) in [
        (158, AccountDecodeError::UnknownStatus),
        (162, AccountDecodeError::UnknownPassState),
    ] {
        for invalid in 4..=255 {
            let mut changed = data.clone();
            changed[offset] = invalid;
            assert_eq!(
                decode_trading_account(&config, &key, config.lev_program_id(), &changed),
                Err(expected)
            );
        }
    }
    let mut violation = data;
    violation[162] = 3;
    assert_eq!(
        decode_trading_account(&config, &key, config.lev_program_id(), &violation)
            .unwrap()
            .pass_pending,
        3
    );
    let wallet_key = address(case, "wallet");
    for invalid in 2..=255 {
        let mut changed = bytes(&case["walletProfile"]["data"]);
        changed[50] = invalid;
        assert_eq!(
            decode_wallet_profile(&config, &wallet_key, config.lev_program_id(), &changed),
            Err(AccountDecodeError::InvalidFlag)
        );
    }
}

#[test]
fn lifecycle_events_require_complete_cpi_data_from_the_correct_program() {
    let config = config();
    let vectors = vectors();
    let case = &vectors["cases"][0];
    for name in ["passRequested", "accountAbandoned"] {
        let data = bytes(&case[name]["data"]);
        let decode = |program: &Pubkey, data: &[u8]| {
            if name == "passRequested" {
                decode_pass_requested_cpi(&config, program, data).map(|_| ())
            } else {
                decode_account_abandoned_cpi(&config, program, data).map(|_| ())
            }
        };
        assert_eq!(
            decode(config.vault_program_id(), &data),
            Err(SdkError::WrongProgram)
        );
        for length in 0..data.len() {
            assert!(decode(config.lev_program_id(), &data[..length]).is_err());
        }
        assert!(decode(config.lev_program_id(), &[data.clone(), vec![0]].concat()).is_err());
        assert!(decode(config.lev_program_id(), &data[8..]).is_err());
        for offset in 0..16 {
            let mut changed = data.clone();
            changed[offset] ^= 1;
            assert!(decode(config.lev_program_id(), &changed).is_err());
        }
    }
}

#[test]
fn closure_returns_rent_to_a_writable_trader_and_release_plan_includes_its_budget() {
    let config = config();
    let trader = Pubkey::new_from_array([9; 32]);
    let close = build_close_account(&config, trader, u64::MAX);
    assert_eq!(close.accounts.len(), 2);
    assert_eq!(close.accounts[0], AccountMeta::new(trader, true));
    assert_eq!(
        close.accounts[1],
        AccountMeta::new(derive_trading_account(&config, &trader, u64::MAX).0, false)
    );
    let release = build_release_account_plan(&config, trader, u64::MAX);
    assert_eq!(release.compute_unit_limit, 400000);
    assert_eq!(release.required_signers, vec![trader]);
    assert_eq!(release.instructions.len(), 2);
    assert_eq!(
        release.instructions[0].program_id.to_string(),
        "ComputeBudget111111111111111111111111111111"
    );
    assert_eq!(
        release.instructions[0].data,
        [vec![2], 400000u32.to_le_bytes().to_vec()].concat()
    );
    assert!(release.instructions[0].accounts.is_empty());
    assert_eq!(
        release.instructions[1],
        build_release_account(&config, trader, u64::MAX)
    );
    let request = build_request_advance(&config, trader, u64::MAX);
    assert_eq!(request.accounts, release.instructions[1].accounts);
    assert_eq!(request.accounts.len(), 10);
    assert_ne!(request.data, release.instructions[1].data);
}

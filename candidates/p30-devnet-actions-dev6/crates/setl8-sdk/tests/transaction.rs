use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::transaction::*;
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
fn key(value: u8) -> Pubkey {
    Pubkey::new_from_array([value; 32])
}
fn input() -> UnsignedTransactionInput {
    UnsignedTransactionInput {
        fee_payer: key(1),
        recent_blockhash: [7; 32],
        instructions: vec![Instruction {
            program_id: key(2),
            accounts: vec![
                AccountMeta::new_readonly(key(3), true),
                AccountMeta::new(key(4), false),
            ],
            data: vec![9],
        }],
        compute_unit_limit: 271000,
        priority_fee_micro_lamports: Some(u64::MAX),
        format: TransactionFormat::Legacy,
        lookup_tables: vec![],
    }
}
fn table(addresses: &[Pubkey]) -> LookupTableInput {
    let mut data = vec![0; 56];
    data[..4].copy_from_slice(&1u32.to_le_bytes());
    data[4..12].copy_from_slice(&u64::MAX.to_le_bytes());
    data[12..20].copy_from_slice(&50u64.to_le_bytes());
    for address in addresses {
        data.extend_from_slice(address.as_ref());
    }
    LookupTableInput {
        address: key(5),
        owner: solana_pubkey::pubkey!("AddressLookupTab1e1111111111111111111111111"),
        data,
        observed_slot: 51,
    }
}

#[test]
fn native_legacy_serialization_preserves_budget_signers_and_payload() {
    let config = config();
    let input = input();
    let result = compile_unsigned_transaction(&config, &input).unwrap();
    assert_eq!(result.compute_unit_limit, 271000);
    assert_eq!(result.required_signers.len(), 2);
    assert_eq!(result.required_signers[0], input.fee_payer);
    assert_eq!(result.unsigned_transaction[0], 2);
    assert!(result.unsigned_transaction[1..129]
        .iter()
        .all(|byte| *byte == 0));
    let restored: solana_message::VersionedMessage =
        bincode::deserialize(&result.serialized_message).unwrap();
    assert_eq!(restored, result.message);
    assert_eq!(
        restored.instructions()[0].data,
        [vec![2], 271000u32.to_le_bytes().to_vec()].concat()
    );
    assert_eq!(
        restored.instructions()[1].data,
        [vec![3], u64::MAX.to_le_bytes().to_vec()].concat()
    );
    assert_eq!(restored.instructions()[2].data, input.instructions[0].data);
}

#[test]
fn v0_resolves_mature_lookup_contents_without_loading_signer_or_program() {
    let config = config();
    let mut input = input();
    input.format = TransactionFormat::V0;
    input.lookup_tables = vec![table(&[key(1), key(2), key(3), key(4)])];
    let result = compile_unsigned_transaction(&config, &input).unwrap();
    assert_eq!(result.message.address_table_lookups().unwrap().len(), 1);
    for static_key in [key(1), key(2), key(3)] {
        assert!(result.message.static_account_keys().contains(&static_key));
    }
    assert!(!result.message.static_account_keys().contains(&key(4)));
}

#[test]
fn native_packet_boundary_includes_every_signature_and_budget_byte() {
    let config = config();
    let mut input = input();
    input.instructions[0].accounts.clear();
    input.priority_fee_micro_lamports = None;
    let mut largest = None;
    for length in 900..1100 {
        input.instructions[0].data = vec![0; length];
        match compile_unsigned_transaction(&config, &input) {
            Ok(result) => largest = Some((length, result)),
            Err(TransactionBuildError::TooLarge(_)) => break,
            Err(error) => panic!("{error}"),
        }
    }
    let (length, result) = largest.unwrap();
    assert_eq!(result.transaction_size, 1232);
    input.instructions[0].data = vec![0; length + 1];
    assert!(matches!(
        compile_unsigned_transaction(&config, &input),
        Err(TransactionBuildError::TooLarge(1233))
    ));
    input.instructions[0].data = vec![0; length];
    input.priority_fee_micro_lamports = Some(0);
    assert!(matches!(
        compile_unsigned_transaction(&config, &input),
        Err(TransactionBuildError::TooLarge(_))
    ));
}

#[test]
fn native_lookup_and_transaction_inputs_fail_closed() {
    let config = config();
    let original = input();
    for limit in [0, 1400001, u32::MAX] {
        let mut input = original.clone();
        input.compute_unit_limit = limit;
        assert!(compile_unsigned_transaction(&config, &input).is_err());
    }
    let snapshot = table(&[key(4)]);
    for length in 0..snapshot.data.len() {
        if length == 56 {
            continue;
        }
        let mut broken = snapshot.clone();
        broken.data.truncate(length);
        assert!(decode_lookup_table(&broken).is_err());
    }
    for offset in [0, 4, 21] {
        let mut broken = snapshot.clone();
        broken.data[offset] = 2;
        assert!(decode_lookup_table(&broken).is_err());
    }
    for slot in [0, 49, 50, u64::MAX] {
        let mut broken = snapshot.clone();
        broken.observed_slot = slot;
        assert!(decode_lookup_table(&broken).is_err());
    }
    let mut broken = snapshot.clone();
    broken.owner = key(1);
    assert!(decode_lookup_table(&broken).is_err());
    let mut bad = original.clone();
    bad.instructions.clear();
    assert!(compile_unsigned_transaction(&config, &bad).is_err());
    let mut bad = original.clone();
    bad.instructions[0].program_id =
        solana_pubkey::pubkey!("ComputeBudget111111111111111111111111111111");
    assert!(compile_unsigned_transaction(&config, &bad).is_err());
    let mut bad = original.clone();
    bad.format = TransactionFormat::V0;
    assert!(compile_unsigned_transaction(&config, &bad).is_err());
    bad.lookup_tables = vec![snapshot.clone(), snapshot.clone()];
    assert!(compile_unsigned_transaction(&config, &bad).is_err());
    let mut bad = original;
    bad.lookup_tables = vec![snapshot];
    assert!(compile_unsigned_transaction(&config, &bad).is_err());
}

#[test]
fn finalize_and_settlement_plans_use_derived_addresses_and_explicit_budget() {
    let config = config();
    let source = settlement::FinalizePassInput {
        payer: key(10),
        trader: key(11),
        challenge_id: u64::MAX,
        next_request_id: u64::MAX,
        vault_build_profile: VaultBuildProfile::Localnet,
    };
    let plan = settlement::build_finalize_pass_plan(&config, &source).unwrap();
    assert_eq!(plan.compute_unit_limit, 400000);
    assert_eq!(plan.required_signers, vec![source.payer]);
    assert_eq!(
        plan.instructions[1].accounts[3].pubkey,
        vault::derive_payout_tally(config.lev_program_id()).0
    );
    let state = bindings_vault::VaultState {
        usdc_mint: key(12),
        usdt_mint: key(13),
        usdc_pool: key(14),
        usdt_pool: key(15),
        sl8_wallet: key(16),
        usdc_floor: 0,
        usdt_floor: 0,
        floor_updated_at: 0,
        open_claims_count: 0,
        open_claims_total: 0,
        marketing_withdrawn_usdc: 0,
        marketing_withdrawn_usdt: 0,
        bond_principal_open_total: 0,
        bond_withdrawal_fees_retained: 0,
        cycle_id: 0,
        cycle_started_at: 0,
        cycle_active: false,
        cycle_owed_snapshot: 0,
        cycle_available_snapshot: 0,
        cycle_eligible_count: 0,
        cycle_processed_count: 0,
        bump: 0,
    };
    let claims = (20..26)
        .map(|value| settlement::SettlementClaim {
            address: key(value),
            trader_wallet: key(value + 10),
        })
        .collect::<Vec<_>>();
    let plan = settlement::build_settle_claims_plan(
        &config,
        VaultBuildProfile::Localnet,
        key(17),
        &state,
        &claims,
    )
    .unwrap();
    assert_eq!(plan.instructions[1].accounts.len(), 25);
    for (index, claim) in claims.iter().enumerate() {
        assert_eq!(
            plan.instructions[1].accounts[8 + index * 3].pubkey,
            vault::derive_associated_token_account(&claim.trader_wallet, &state.usdc_mint).0
        );
    }
    assert!(settlement::build_settle_claims_plan(
        &config,
        VaultBuildProfile::Localnet,
        key(17),
        &state,
        &[]
    )
    .is_err());
    assert!(settlement::build_settle_claims_plan(
        &config,
        VaultBuildProfile::Localnet,
        key(17),
        &state,
        &[claims[0].clone(), claims[0].clone()]
    )
    .is_err());
    let result = compile_unsigned_transaction(
        &config,
        &UnsignedTransactionInput {
            fee_payer: key(17),
            recent_blockhash: [7; 32],
            instructions: plan.instructions[1..].to_vec(),
            compute_unit_limit: plan.compute_unit_limit,
            priority_fee_micro_lamports: None,
            format: TransactionFormat::Legacy,
            lookup_tables: vec![],
        },
    )
    .unwrap();
    assert!(result.transaction_size <= 1232);
}

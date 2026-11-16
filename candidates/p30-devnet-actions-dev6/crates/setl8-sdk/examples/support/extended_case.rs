#[path = "extended_json.rs"]
mod extended_json;

use serde_json::{json, Value};
use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::*;

pub fn config() -> DevelopmentConfig {
    DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap()
}

pub fn bytes(value: &Value) -> Vec<u8> {
    let value = value.as_str().unwrap();
    (0..value.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&value[offset..offset + 2], 16).unwrap())
        .collect()
}

pub fn key(value: &Value) -> Pubkey {
    Pubkey::new_from_array(bytes(value).try_into().unwrap())
}

pub fn profile(case: &Value) -> VaultBuildProfile {
    if case["input"]["vaultBuildProfile"] == "localnet" {
        VaultBuildProfile::Localnet
    } else {
        VaultBuildProfile::Default
    }
}

pub fn decode_record(
    case: &Value,
    name: &str,
    owner: Pubkey,
    address: Pubkey,
    data: &[u8],
) -> Result<Value, DecodeError> {
    let config = config();
    match name {
        "SectorConfig" => decode_sector_config(&config, &address, &owner, data)
            .map(|value| extended_json::sector_config(&value)),
        "RuleSet" => decode_ruleset(&config, &address, &owner, data)
            .map(|value| extended_json::rule_set(&value)),
        "Market" => decode_market(&config, &address, &owner, data)
            .map(|value| extended_json::market(&value)),
        "VaultState" => decode_vault_state(&config, profile(case), &address, &owner, data)
            .map(|value| extended_json::vault_state(&value)),
        _ => decode_lev_event_cpi(&config, &owner, data)
            .map(|value| extended_json::event(&value)["value"].clone()),
    }
}

pub fn identity(case: &Value, name: &str) -> (Pubkey, Pubkey) {
    let config = config();
    let pda = match name {
        "SectorConfig" => "config",
        "RuleSet" => "ruleset",
        "Market" => "market",
        "VaultState" => "vaultState",
        _ => return (*config.lev_program_id(), Pubkey::default()),
    };
    let owner = if name == "VaultState" {
        *config.vault_program_id()
    } else {
        *config.lev_program_id()
    };
    (
        owner,
        case["pdas"][pda]["address"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap(),
    )
}

fn instruction(value: Instruction) -> Value {
    json!({"program": value.program_id.to_string(), "data": value.data.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "accounts": value.accounts.iter().map(|meta| json!([meta.pubkey.to_string(), meta.is_signer, meta.is_writable])).collect::<Vec<_>>()})
}

pub fn evaluate(case: &Value) -> Value {
    let config = config();
    let input = &case["input"];
    let records = case["records"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, record)| {
            let (owner, address) = identity(case, name);
            (
                name.clone(),
                decode_record(case, name, owner, address, &bytes(&record["data"])).unwrap(),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let accounts = PurchaseAccounts {
        trader: key(&input["trader"]),
        next_challenge_id: input["nextChallengeId"].as_str().unwrap().parse().unwrap(),
        ruleset_version: input["rulesetVersion"].as_u64().unwrap() as u16,
        vault_build_profile: profile(case),
        trader_token_account: key(&input["traderTokenAccount"]),
        mint: key(&input["mint"]),
        vault_sl8_token_account: key(&input["vaultSl8TokenAccount"]),
        fee_token_account: key(&input["feeTokenAccount"]),
    };
    let pdas = [
        ("ruleset", derive_ruleset(&config, accounts.ruleset_version)),
        (
            "market",
            derive_market(&config, input["marketId"].as_u64().unwrap() as u16),
        ),
        ("vaultState", derive_vault_state(&config, profile(case))),
        (
            "pool",
            derive_vault_pool(&config, profile(case), &accounts.mint),
        ),
    ]
    .into_iter()
    .map(|(name, (address, bump))| {
        (
            name.to_string(),
            json!({"address": address.to_string(), "bump": bump}),
        )
    })
    .collect::<serde_json::Map<_, _>>();
    let journal_vectors: Value = serde_json::from_str(include_str!(
        "../../vendor/journal-types/tests/vectors.json"
    ))
    .unwrap();
    let journal_accounts = JournalInstructionAccounts {
        evaluator: accounts.mint,
        trader: accounts.trader,
        challenge_id: accounts.next_challenge_id,
        ruleset_version: accounts.ruleset_version,
    };
    let mut journal_plans = Vec::new();
    for format in [
        JournalTransactionFormat::Legacy,
        JournalTransactionFormat::V0Lookup,
    ] {
        for kind in [
            JournalInstructionKind::PostJournal,
            JournalInstructionKind::ReportFail(journal::FailReason::StaticFloor),
            JournalInstructionKind::ReportFail(journal::FailReason::PhaseQuick),
        ] {
            let plan = build_evaluator_batch_plan(
                &config,
                &journal_accounts,
                &EvaluatorBatchInput {
                    kind,
                    batch_bytes: bytes(&journal_vectors["batch3"]["bytes"]),
                    markets: vec![3],
                    cu_limit: 270000,
                    tx_format: format,
                },
            )
            .unwrap();
            journal_plans.push(json!({"instructions": plan.plan.instructions.into_iter().map(instruction).collect::<Vec<_>>(), "requiredSigners": plan.plan.required_signers.iter().map(ToString::to_string).collect::<Vec<_>>(), "computeUnitLimit": plan.plan.compute_unit_limit, "format": format!("{:?}", plan.tx_format)}));
        }
    }
    let purchase_plans = [build_open_account_plan(&config, &accounts, input["tierIndex"].as_u64().unwrap() as u8), build_reset_account_plan(&config, &accounts, input["previousChallengeId"].as_str().unwrap().parse().unwrap())].into_iter().map(|plan| json!({"instructions": plan.instructions.into_iter().map(instruction).collect::<Vec<_>>(), "requiredSigners": plan.required_signers.iter().map(ToString::to_string).collect::<Vec<_>>(), "computeUnitLimit": plan.compute_unit_limit})).collect::<Vec<_>>();
    json!({"records": records, "pdas": pdas, "journalPlans": journal_plans, "purchasePlans": purchase_plans, "instructions": {
        "open_account": instruction(build_open_account(&config, &accounts, input["tierIndex"].as_u64().unwrap() as u8)),
        "reset_account": instruction(build_reset_account(&config, &accounts, input["previousChallengeId"].as_str().unwrap().parse().unwrap()))
    }})
}

#[path = "support/lifecycle_json.rs"]
mod lifecycle_json;

use serde_json::{json, Value};
use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::*;
use std::io::{self, Read};

fn bytes(value: &Value) -> Vec<u8> {
    let text = value.as_str().unwrap();
    (0..text.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&text[offset..offset + 2], 16).unwrap())
        .collect()
}

fn instruction(value: &Instruction) -> Value {
    json!({"program": value.program_id.to_string(), "data": value.data.iter().map(|byte| format!("{byte:02x}")).collect::<String>(),
           "accounts": value.accounts.iter().map(|meta| json!([meta.pubkey.to_string(), meta.is_signer, meta.is_writable])).collect::<Vec<_>>()})
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Value = serde_json::from_str(&input).unwrap();
    let config = DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap();
    let output: Vec<Value> = cases.as_array().unwrap().iter().map(|case| {
        let trader = Pubkey::new_from_array(bytes(&case["trader"]).try_into().unwrap());
        let challenge = case["challengeId"].as_str().unwrap().parse().unwrap();
        let trading_address = case["pdas"]["tradingAccount"]["address"].as_str().unwrap().parse().unwrap();
        let wallet_address = case["pdas"]["wallet"]["address"].as_str().unwrap().parse().unwrap();
        let trading = decode_trading_account(&config, &trading_address, config.lev_program_id(), &bytes(&case["tradingAccount"]["data"])).unwrap();
        let wallet = decode_wallet_profile(&config, &wallet_address, config.lev_program_id(), &bytes(&case["walletProfile"]["data"])).unwrap();
        let requested = decode_pass_requested_cpi(&config, config.lev_program_id(), &bytes(&case["passRequested"]["data"])).unwrap();
        let abandoned = decode_account_abandoned_cpi(&config, config.lev_program_id(), &bytes(&case["accountAbandoned"]["data"])).unwrap();
        let plan = build_release_account_plan(&config, trader, challenge);
        let pdas = [
            ("tradingAccount", derive_trading_account(&config, &trader, challenge)),
            ("wallet", derive_wallet_profile(&config, &trader)),
            ("config", derive_sector_config(&config)),
            ("sectorAuthority", derive_sector_authority(&config)),
            ("productRegistry", derive_product_registry(&config)),
            ("vaultTraderState", derive_vault_trader_state(&config, &trader, challenge)),
            ("eventAuthority", derive_event_authority(&config)),
        ].into_iter().map(|(name, (address, bump))| (name.to_string(), json!({"address": address.to_string(), "bump": bump}))).collect::<serde_json::Map<_, _>>();
        json!({"tradingAccount": lifecycle_json::trading_account(&trading), "walletProfile": lifecycle_json::wallet_profile(&wallet),
               "passRequested": lifecycle_json::pass_requested(&requested), "accountAbandoned": lifecycle_json::account_abandoned(&abandoned),
               "pdas": pdas,
               "instructions": {"request_advance": instruction(&build_request_advance(&config, trader, challenge)),
                                "release_account": instruction(&build_release_account(&config, trader, challenge)),
                                "close_account": instruction(&build_close_account(&config, trader, challenge))},
               "plan": {"instructions": plan.instructions.iter().map(instruction).collect::<Vec<_>>(),
                         "requiredSigners": plan.required_signers.iter().map(ToString::to_string).collect::<Vec<_>>(), "computeUnitLimit": plan.compute_unit_limit}})
    }).collect();
    println!("{}", serde_json::to_string(&output).unwrap());
}

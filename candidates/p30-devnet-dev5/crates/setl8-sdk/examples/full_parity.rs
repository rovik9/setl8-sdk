#[path = "support/full_lev_json.rs"]
mod lev_json;
#[path = "support/full_vault_json.rs"]
mod vault_json;

use serde_json::{json, Value};
use setl8_sdk::bindings::{AdminApproval, BindingOptions};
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
fn hex(value: &[u8]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn key(value: &Value) -> Pubkey {
    value.as_str().unwrap().parse().unwrap()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let document: Value = serde_json::from_str(&input).unwrap();
    let config = DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap();
    let instructions=document["instructions"].as_array().unwrap().iter().map(|case| {
        let options=BindingOptions { admin_approval: match case["approval"].as_str().unwrap() { "adminA"=>AdminApproval::AdminA,"adminB"=>AdminApproval::AdminB,_=>AdminApproval::Both }, remaining_accounts: case["remaining"].as_array().unwrap().iter().map(|meta| AccountMeta { pubkey:key(&meta["pubkey"]), is_signer:meta["isSigner"].as_bool().unwrap(),is_writable:meta["isWritable"].as_bool().unwrap() }).collect() };
        let result=if case["program"]=="lev" {lev_json::instruction(&config,&bytes(&case["data"]),&case["accounts"],&options)} else {vault_json::instruction(&config,&bytes(&case["data"]),&case["accounts"],&options)};
        let (name,args,instruction)=result.unwrap();
        json!({"name":name,"args":args,"data":hex(&instruction.data),"metas":instruction.accounts.iter().map(|meta|json!([meta.pubkey.to_string(),meta.is_signer,meta.is_writable])).collect::<Vec<_>>()})
    }).collect::<Vec<_>>();
    let accounts = document["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let profile = if case["profile"] == "localnet" {
                VaultBuildProfile::Localnet
            } else {
                VaultBuildProfile::Default
            };
            let value = vault::decode_vault_account(
                &config,
                profile,
                &key(&case["address"]),
                config.vault_program_id(),
                &bytes(&case["data"]),
            )
            .unwrap();
            vault_json::account(&value)
        })
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"instructions":instructions,"accounts":accounts})
    );
}

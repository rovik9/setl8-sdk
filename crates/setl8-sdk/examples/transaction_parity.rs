use serde_json::{json, Value};
use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::transaction::*;
use setl8_sdk::*;
use std::io::{self, Read};

fn key(value: &Value) -> Pubkey {
    value.as_str().unwrap().parse().unwrap()
}
fn bytes(value: &Value) -> Vec<u8> {
    let value = value.as_str().unwrap();
    (0..value.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&value[offset..offset + 2], 16).unwrap())
        .collect()
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    let config = DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap();
    let output=cases.iter().map(|case|{
let input=UnsignedTransactionInput{
fee_payer:key(&case["feePayer"]),recent_blockhash:bytes(&case["blockhashHex"]).try_into().unwrap(),compute_unit_limit:case["computeUnitLimit"].as_u64().unwrap()as u32,priority_fee_micro_lamports:case.get("priorityFeeMicroLamports").map(|value|value.as_str().unwrap().parse().unwrap()),format:if case["format"]=="v0"{TransactionFormat::V0}else{TransactionFormat::Legacy},
instructions:case["instructions"].as_array().unwrap().iter().map(|instruction|Instruction{program_id:key(&instruction["program"]),data:bytes(&instruction["data"]),accounts:instruction["keys"].as_array().unwrap().iter().map(|meta|AccountMeta{pubkey:key(&meta[0]),is_signer:meta[1].as_bool().unwrap(),is_writable:meta[2].as_bool().unwrap()}).collect()}).collect(),
lookup_tables:case["lookupTables"].as_array().unwrap().iter().map(|table|LookupTableInput{address:key(&table["address"]),owner:key(&table["owner"]),data:bytes(&table["data"]),observed_slot:table["observedSlot"].as_u64().unwrap()}).collect(),
};
match compile_unsigned_transaction(&config,&input){Ok(value)=>json!({"bytes":value.unsigned_transaction.iter().map(|byte|format!("{byte:02x}")).collect::<String>(),"size":value.transaction_size}),Err(_)=>Value::Null}
}).collect::<Vec<_>>();
    println!("{}", serde_json::to_string(&output).unwrap());
}

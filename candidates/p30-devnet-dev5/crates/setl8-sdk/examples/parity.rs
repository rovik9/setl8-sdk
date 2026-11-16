use serde_json::{json, Value};
use setl8_sdk::generated::{INTERFACE_ID, LEV_PROGRAM_ID, VAULT_PROGRAM_ID};
use setl8_sdk::*;
use std::io::{self, Read};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bytes(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|offset| u8::from_str_radix(&text[offset..offset + 2], 16).unwrap())
        .collect()
}

fn integer(value: &Value, key: &str) -> u64 {
    value[key].as_str().unwrap().parse().unwrap()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let request: Value = serde_json::from_str(&input).unwrap();
    let config = DevelopmentConfig::new(
        INTERFACE_ID,
        "localnet",
        [7; 32],
        LEV_PROGRAM_ID.parse().unwrap(),
        VAULT_PROGRAM_ID.parse().unwrap(),
    )
    .unwrap();
    let output: Vec<Value> = request.as_array().unwrap().iter().map(|case| {
        let fields = &case["fields"];
        let order = OrderIntent {
            kind: IntentKind::from_u8(integer(fields, "kind").try_into().unwrap()).unwrap(),
            market: integer(fields, "market").try_into().unwrap(), side: integer(fields, "side").try_into().unwrap(),
            qty: integer(fields, "qty"), price_e12: integer(fields, "priceE12"), sl_e12: integer(fields, "slE12"), tp_e12: integer(fields, "tpE12"),
            target_nonce: integer(fields, "targetNonce").try_into().unwrap(), client_time: fields["clientTime"].as_str().unwrap().parse().unwrap(),
        };
        let encoded = encode_order(&order).unwrap();
        let account: [u8; 32] = bytes(case["account"].as_str().unwrap()).try_into().unwrap();
        let nonce: u32 = integer(case, "nonce").try_into().unwrap();
        let trader = Pubkey::new_from_array(account);
        let challenge_id = integer(case, "challengeId");
        let instruction = build_cancel_pass(&config, trader, challenge_id);
        let pda = derive_trading_account(&config, &trader, challenge_id);
        let event_authority = derive_event_authority(&config);
        let event = decode_pass_cancelled_cpi(&config, config.lev_program_id(), &bytes(case["event"].as_str().unwrap())).unwrap();
        json!({"order": hex(&encoded), "message": hex(&signing_message(&account, nonce, &encoded).unwrap()),
               "pda": pda.0.to_string(), "bump": pda.1, "eventAuthority": event_authority.0.to_string(), "eventBump": event_authority.1,
               "instruction": {"program": instruction.program_id.to_string(), "data": hex(&instruction.data),
                   "accounts": instruction.accounts.iter().map(|meta| json!([meta.pubkey.to_string(), meta.is_signer, meta.is_writable])).collect::<Vec<_>>()},
               "event": {"account": event.account.to_string(), "phase": event.phase, "time": event.time.to_string()}})
    }).collect();
    println!("{}", serde_json::to_string(&output).unwrap());
}

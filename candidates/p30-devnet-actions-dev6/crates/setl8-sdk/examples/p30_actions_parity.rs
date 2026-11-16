#[path = "support/p30_actions_case.rs"]
mod support;
use serde_json::{json, Value};
use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let input: Value = serde_json::from_str(&s).unwrap();
    let f = &input["synthetic"];
    let ctx = support::context(f);
    let history = ctx
        .map_settlement_history(&support::history(&ctx, f, Some(&input["actual"])))
        .unwrap();
    println!(
        "{}",
        json!({"actions":f["cases"].as_array().unwrap().iter().map(|c|support::evaluate(&ctx,c)).collect::<Vec<_>>(),"actualHistory":support::normal_history(&history),"transport":history.to_transport()})
    );
}

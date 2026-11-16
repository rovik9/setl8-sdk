#[path = "support/extended_case.rs"]
mod extended_case;

use serde_json::Value;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    let output: Vec<Value> = cases.iter().map(extended_case::evaluate).collect();
    println!("{}", serde_json::to_string(&output).unwrap());
}

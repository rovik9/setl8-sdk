#[path = "support/p30_case.rs"]
mod support;
use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let value: serde_json::Value = serde_json::from_str(&s).unwrap();
    println!(
        "{}",
        serde_json::Value::Array(
            value["cases"]
                .as_array()
                .unwrap()
                .iter()
                .map(support::evaluate)
                .collect()
        )
    );
}

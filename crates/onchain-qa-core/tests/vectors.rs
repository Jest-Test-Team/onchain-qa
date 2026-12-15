//! Golden test vectors shared by the Rust, npm and Go packages.
//!
//! This test computes every vector from the core and compares it with `testdata/vectors.json`.
//! The npm and Go test suites run the same vectors through WebAssembly, so all three bindings are
//! held to byte-identical results. Regenerate after an intended change with:
//!
//!     ONCHAIN_QA_UPDATE_VECTORS=1 cargo test -p onchain-qa-core --test vectors

use std::collections::BTreeMap;
use std::path::PathBuf;

use onchain_qa_core::{api, cli};
use serde_json::{Value, json};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

const ADDRESSES: [&str; 8] = [
    "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t",
    "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u",
    " TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t",
    "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6",
    "T0abc",
    "0x0000000000000000000000000000000000000000",
    "",
    "tr7nhqjekqxgtci8q8zy4pl8otszgjlj6t",
];

const CLI: [(&[&str], Option<&str>); 12] = [
    (&["--help"], None),
    (
        &["address", "validate", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"],
        None,
    ),
    (
        &[
            "address",
            "validate",
            "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u",
            "T0abc",
        ],
        None,
    ),
    (
        &[
            "address",
            "validate",
            "--json",
            "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u",
        ],
        None,
    ),
    (&["address", "gen", "--seed", "42"], None),
    (&["address", "gen", "--seed=42", "--format", "csv"], None),
    (
        &["ledger", "check", "ledger_sample.csv"],
        Some("ledger_sample.csv"),
    ),
    (
        &["ledger", "check", "ledger_broken.csv", "--json"],
        Some("ledger_broken.csv"),
    ),
    (&["cases"], None),
    (&["cases", "--format", "csv"], None),
    (&["address", "gen", "--seed", "-1"], None),
    (&["frobnicate"], None),
];

fn compute() -> Value {
    let validate: Vec<Value> = ADDRESSES
        .iter()
        .map(|a| json!({ "input": a, "expected": api::call("address.validate", json!({ "address": a }).to_string().as_bytes())["ok"] }))
        .collect();
    let generate: Vec<Value> = [0u64, 1, 42, u64::from(u32::MAX)]
        .iter()
        .map(|s| json!({ "seed": s, "expected": api::call("address.generate", json!({ "seed": s }).to_string().as_bytes())["ok"] }))
        .collect();
    let ledger: Vec<Value> = ["ledger_sample.csv", "ledger_broken.csv"]
        .iter()
        .map(|f| {
            let csv = std::fs::read_to_string(testdata().join(f)).unwrap();
            json!({ "file": f, "expected": api::call("ledger.check_csv", json!({ "csv": csv }).to_string().as_bytes()) })
        })
        .collect();
    let cli: Vec<Value> = CLI
        .iter()
        .map(|(args, file)| {
            let mut files = BTreeMap::new();
            if let Some(f) = file {
                files.insert(f.to_string(), std::fs::read_to_string(testdata().join(f)).unwrap());
            }
            let req = cli::Request { args: args.iter().map(|s| s.to_string()).collect(), files, entropy: None };
            let res = cli::run(&req);
            json!({ "args": args, "file": file, "stdout": res.stdout, "stderr": res.stderr, "exit": res.exit })
        })
        .collect();
    json!({ "validate": validate, "generate": generate, "ledger": ledger, "cli": cli })
}

#[test]
fn vectors_match() {
    let path = testdata().join("vectors.json");
    let actual = compute();
    if std::env::var_os("ONCHAIN_QA_UPDATE_VECTORS").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&actual).unwrap() + "\n").unwrap();
        return;
    }
    let expected: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("testdata/vectors.json"))
            .unwrap();
    assert_eq!(
        actual, expected,
        "vectors changed: rerun with ONCHAIN_QA_UPDATE_VECTORS=1 and review the diff"
    );
}

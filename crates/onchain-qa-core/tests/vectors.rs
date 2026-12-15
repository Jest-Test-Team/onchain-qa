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

/// `(chain, address)` pairs for `address.validate`.
const ADDRESSES: [(&str, &str); 27] = [
    ("tron", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"),
    ("tron", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"),
    ("tron", " TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"),
    ("tron", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6"),
    ("tron", "T0abc"),
    ("tron", "0x0000000000000000000000000000000000000000"),
    ("tron", ""),
    ("tron", "tr7nhqjekqxgtci8q8zy4pl8otszgjlj6t"),
    ("evm", "0xdAC17F958D2ee523a2206206994597C13D831ec7"),
    ("evm", "0xdac17f958d2ee523a2206206994597c13d831ec7"),
    ("evm", "0xDAC17F958D2ee523a2206206994597C13D831ec7"),
    ("evm", "dAC17F958D2ee523a2206206994597C13D831ec7"),
    ("evm", "0xdAC17F958D2ee523a2206206994597C13D831ec"),
    ("evm", "0xgAC17F958D2ee523a2206206994597C13D831ec7"),
    ("btc", "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"),
    ("btc", "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"),
    ("btc", "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
    ("btc", "BC1QAR0SRRR7XFKVY5L643LYDNW9RE59GTZZWF5MDQ"),
    ("btc", "BC1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
    ("btc", "tb1qqurswpc8qurswpc8qurswpc8qurswpc800zzll"),
    (
        "btc",
        "bc1ppyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysczn77x",
    ),
    (
        "btc",
        "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0",
    ),
    ("sol", "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    ("sol", "11111111111111111111111111111111"),
    ("sol", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"),
    ("sol", "Tokenkeg0feZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    ("sol", " TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
];

/// Inputs for `address.detect`: one per chain, typos, shapes no chain accepts.
const DETECT: [&str; 10] = [
    "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t",
    "0xdAC17F958D2ee523a2206206994597C13D831ec7",
    "0xdac17f958d2ee523a2206206994597c13d831ec7",
    "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
    "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
    "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u",
    "0xDAC17F958D2ee523a2206206994597C13D831ec7",
    " 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
    "hello",
];

const CLI: [(&[&str], Option<&str>); 17] = [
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
    (
        &[
            "address",
            "validate",
            "--chain",
            "evm",
            "0xdAC17F958D2ee523a2206206994597C13D831ec7",
            "0xdac17f958d2ee523a2206206994597c13d831ec7",
            "0xDAC17F958D2ee523a2206206994597C13D831ec7",
        ],
        None,
    ),
    (
        &[
            "address",
            "validate",
            "--chain=btc",
            "--json",
            "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
            "tb1qqurswpc8qurswpc8qurswpc8qurswpc800zzll",
        ],
        None,
    ),
    (
        &[
            "address",
            "detect",
            "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t",
            "0xdac17f958d2ee523a2206206994597c13d831ec7",
            "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
            "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
            "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u",
            "hello",
        ],
        None,
    ),
    (
        &[
            "address",
            "detect",
            "--json",
            "0xDAC17F958D2ee523a2206206994597C13D831ec7",
        ],
        None,
    ),
    (&["address", "validate", "--chain", "doge", "x"], None),
];

fn compute() -> Value {
    let validate: Vec<Value> = ADDRESSES
        .iter()
        .map(|(chain, a)| json!({ "chain": chain, "input": a, "expected": api::call("address.validate", json!({ "address": a, "chain": chain }).to_string().as_bytes())["ok"] }))
        .collect();
    let detect: Vec<Value> = DETECT
        .iter()
        .map(|a| json!({ "input": a, "expected": api::call("address.detect", json!({ "address": a }).to_string().as_bytes())["ok"] }))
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
    json!({ "validate": validate, "detect": detect, "generate": generate, "ledger": ledger, "cli": cli })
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

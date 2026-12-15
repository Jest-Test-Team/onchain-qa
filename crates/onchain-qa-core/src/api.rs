//! JSON operations exposed to the npm and Go packages through WebAssembly.
//!
//! Every call returns `{"ok": value}` or `{"err": {"code", "message"}}`. [`dispatch`] is plain
//! Rust, so it is tested natively.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::chain::Chain;
use crate::{VERSION, address, cases, cli, generate, ledger};

/// ABI revision. Hosts refuse a module with a different major revision.
pub const ABI_VERSION: &str = "1.1";

pub const OPS: [&str; 8] = [
    "abi.version",
    "address.detect",
    "address.generate",
    "address.validate",
    "cases.kyt",
    "cli.run",
    "ledger.check_csv",
    "abi.ops",
];

#[derive(Deserialize)]
struct ValidateIn {
    address: String,
    /// Defaults to TRON, the only chain before ABI 1.1.
    #[serde(default)]
    chain: Option<String>,
}

#[derive(Deserialize)]
struct DetectIn {
    address: String,
}

#[derive(Deserialize)]
struct GenerateIn {
    #[serde(default)]
    seed: Option<u64>,
    #[serde(default)]
    entropy: Option<String>,
}

#[derive(Deserialize)]
struct LedgerIn {
    csv: String,
}

fn error(code: &str, message: impl std::fmt::Display) -> Value {
    json!({ "err": { "code": code, "message": message.to_string() } })
}

fn parse<'a, T: Deserialize<'a>>(input: &'a [u8]) -> Result<T, Value> {
    serde_json::from_slice(input).map_err(|e| error("invalid_input", e))
}

fn ok(v: impl serde::Serialize) -> Value {
    json!({ "ok": v })
}

pub fn call(op: &str, input: &[u8]) -> Value {
    let result = match op {
        "abi.version" => Ok(ok(json!({ "abi": ABI_VERSION, "module": VERSION }))),
        "abi.ops" => Ok(ok(OPS)),
        "address.validate" => parse::<ValidateIn>(input).and_then(|i| {
            let chain = match i.chain.as_deref() {
                None => Chain::Tron,
                Some(name) => Chain::parse(name).map_err(|m| error("invalid_input", m))?,
            };
            Ok(ok(address::validate(chain, &i.address)))
        }),
        "address.detect" => parse::<DetectIn>(input).map(|i| ok(address::detect(&i.address))),
        "address.generate" => parse::<GenerateIn>(input).and_then(|i| {
            let account = match (i.seed, i.entropy) {
                (Some(seed), _) => generate::account_from_seed(seed),
                (None, Some(e)) => {
                    generate::account_from_entropy(&e).map_err(|m| error("invalid_input", m))?
                }
                (None, None) => {
                    return Err(error(
                        "invalid_input",
                        "give a seed or 40 hex characters of entropy",
                    ));
                }
            };
            Ok(ok(generate::generate(&account)))
        }),
        "ledger.check_csv" => parse::<LedgerIn>(input).map(|i| match ledger::check_csv(&i.csv) {
            Ok(r) => ok(r),
            Err(e) => error(e.code, e.message),
        }),
        "cases.kyt" => Ok(ok(cases::KYT)),
        "cli.run" => parse::<cli::Request>(input).map(|r| ok(cli::run(&r))),
        _ => Err(error("unknown_op", format!("unknown operation `{op}`"))),
    };
    result.unwrap_or_else(|e| e)
}

/// [`call`] as JSON bytes: the WebAssembly export returns these.
pub fn dispatch(op: &str, input: &[u8]) -> Vec<u8> {
    serde_json::to_vec(&call(op, input)).expect("JSON value serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelopes() {
        assert_eq!(call("abi.version", b"null")["ok"]["abi"], ABI_VERSION);
        assert_eq!(call("nope", b"null")["err"]["code"], "unknown_op");
        assert_eq!(
            call("address.validate", b"{}")["err"]["code"],
            "invalid_input"
        );
        assert_eq!(
            call("address.generate", b"{}")["err"]["code"],
            "invalid_input"
        );
        assert_eq!(
            call("address.validate", br#"{"address":"T1"}"#)["ok"]["valid"],
            false
        );
        assert_eq!(
            call(
                "address.validate",
                br#"{"address":"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa","chain":"btc"}"#
            )["ok"]["valid"],
            true
        );
        assert_eq!(
            call("address.validate", br#"{"address":"x","chain":"doge"}"#)["err"]["code"],
            "invalid_input"
        );
        assert_eq!(
            call(
                "address.detect",
                br#"{"address":"0xdAC17F958D2ee523a2206206994597C13D831ec7"}"#
            )["ok"]["matches"][0]["chain"],
            "evm"
        );
        assert_eq!(
            call("ledger.check_csv", br#"{"csv":"a\n"}"#)["err"]["code"],
            "no_rows"
        );
        assert_eq!(
            call("cases.kyt", b"null")["ok"].as_array().unwrap().len(),
            13
        );
    }

    #[test]
    fn every_listed_op_is_handled() {
        for op in OPS {
            assert_ne!(call(op, b"null")["err"]["code"], "unknown_op", "{op}");
        }
    }
}

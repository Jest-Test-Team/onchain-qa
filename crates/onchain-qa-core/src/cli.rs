//! The `onchain-qa` command line, shared by every binding.
//!
//! Hosts (the Rust binary, the npm bin, the Go command) only do I/O: they pass the arguments,
//! the contents of files the command asked for, and fresh randomness, then print the result.
//! Because the parsing and formatting live here, the three CLIs print byte-identical output.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::address::{self, Detection};
use crate::chain::Chain;
use crate::{VERSION, cases, generate, ledger};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Request {
    pub args: Vec<String>,
    /// Contents of files named in `args`, keyed by the path as written.
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    /// 40 hex characters of fresh randomness, used when no `--seed` is given.
    #[serde(default)]
    pub entropy: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Response {
    pub stdout: String,
    pub stderr: String,
    pub exit: i32,
    /// When non-empty, the host must read these files and call again with them in `files`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub need_files: Vec<String>,
}

pub const USAGE: &str = "\
onchain-qa: QA toolkit for blockchain tracing and KYT tools

Usage:
  onchain-qa address validate <ADDRESS>... [--chain <CHAIN>] [--json]
  onchain-qa address detect <ADDRESS>... [--json]
  onchain-qa address gen [--seed <N>] [--format table|csv|json]
  onchain-qa ledger check <FILE.csv> [--json]
  onchain-qa cases [--format table|csv|json]
  onchain-qa --version | --help

Chains: tron (default), evm, btc, sol

Exit codes:
  0  success (all addresses valid; ledger consistent)
  1  a finding (an invalid address; an inconsistent ledger)
  2  usage or input error
";

fn out(stdout: String, exit: i32) -> Response {
    Response {
        stdout,
        exit,
        ..Default::default()
    }
}

fn usage_error(msg: &str) -> Response {
    Response {
        stderr: format!("error: {msg}\n\n{USAGE}"),
        exit: 2,
        ..Default::default()
    }
}

fn input_error(msg: &str) -> Response {
    Response {
        stderr: format!("error: {msg}\n"),
        exit: 2,
        ..Default::default()
    }
}

/// Splits arguments into positionals and `--flag [value]` options.
struct Parsed {
    positional: Vec<String>,
    flags: BTreeMap<String, Option<String>>,
}

fn parse(args: &[String], takes_value: &[&str]) -> Result<Parsed, String> {
    let mut p = Parsed {
        positional: Vec::new(),
        flags: BTreeMap::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let Some(name) = a.strip_prefix("--") {
            let (name, inline) = match name.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (name, None),
            };
            let value = if takes_value.contains(&name) {
                Some(match inline {
                    Some(v) => v,
                    None => it
                        .next()
                        .cloned()
                        .ok_or(format!("--{name} needs a value"))?,
                })
            } else if inline.is_some() {
                return Err(format!("--{name} takes no value"));
            } else {
                None
            };
            p.flags.insert(name.to_string(), value);
        } else {
            p.positional.push(a.clone());
        }
    }
    Ok(p)
}

fn check_flags(p: &Parsed, allowed: &[&str]) -> Result<(), String> {
    match p.flags.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(format!("unknown option --{k}")),
        None => Ok(()),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Table,
    Csv,
    Json,
}

fn format_of(p: &Parsed) -> Result<Format, String> {
    match p.flags.get("format").cloned().flatten().as_deref() {
        None | Some("table") => Ok(Format::Table),
        Some("csv") => Ok(Format::Csv),
        Some("json") => Ok(Format::Json),
        Some(other) => Err(format!("unknown format {other:?}: use table, csv or json")),
    }
}

fn json<T: Serialize>(v: &T) -> String {
    serde_json::to_string_pretty(v).expect("serializable") + "\n"
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) || s.trim() != s {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_line(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|f| csv_field(f))
        .collect::<Vec<_>>()
        .join(",")
        + "\n"
}

pub fn run(req: &Request) -> Response {
    let args = &req.args;
    match args.first().map(String::as_str) {
        None | Some("--help" | "-h" | "help") => out(USAGE.to_string(), 0),
        Some("--version" | "-V") => out(format!("onchain-qa {VERSION}\n"), 0),
        Some("address") => match args.get(1).map(String::as_str) {
            Some("validate") => address_validate(&args[2..]),
            Some("detect") => address_detect(&args[2..]),
            Some("gen") => address_gen(&args[2..], req.entropy.as_deref()),
            _ => usage_error("expected `address validate`, `address detect` or `address gen`"),
        },
        Some("ledger") => match args.get(1).map(String::as_str) {
            Some("check") => ledger_check(&args[2..], &req.files),
            _ => usage_error("expected `ledger check <FILE.csv>`"),
        },
        Some("cases") => kyt_cases(&args[1..]),
        Some(other) => usage_error(&format!("unknown command {other:?}")),
    }
}

fn address_validate(args: &[String]) -> Response {
    let p = match parse(args, &["chain"])
        .and_then(|p| check_flags(&p, &["json", "chain"]).map(|_| p))
    {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    let chain = match p.flags.get("chain").cloned().flatten() {
        None => Chain::Tron,
        Some(name) => match Chain::parse(&name) {
            Ok(c) => c,
            Err(e) => return usage_error(&e),
        },
    };
    if p.positional.is_empty() {
        return usage_error("give at least one address");
    }
    let results: Vec<_> = p
        .positional
        .iter()
        .map(|a| address::validate(chain, a))
        .collect();
    let exit = if results.iter().all(|r| r.valid) {
        0
    } else {
        1
    };
    if p.flags.contains_key("json") {
        return out(json(&results), exit);
    }
    let mut s = String::new();
    for r in &results {
        match (r.reason, r.note) {
            (None, None) => writeln!(s, "valid    {:?}", r.input),
            (None, Some(note)) => writeln!(s, "valid    {:?}  note: {note}", r.input),
            (Some(reason), _) => writeln!(
                s,
                "INVALID  {:?}  {}: {}",
                r.input,
                json_name(reason),
                address::message(chain, reason)
            ),
        }
        .unwrap();
    }
    out(s, exit)
}

fn address_detect(args: &[String]) -> Response {
    let p = match parse(args, &[]).and_then(|p| check_flags(&p, &["json"]).map(|_| p)) {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    if p.positional.is_empty() {
        return usage_error("give at least one address");
    }
    let results: Vec<Detection> = p.positional.iter().map(|a| address::detect(a)).collect();
    let exit = if results.iter().all(|d| !d.matches.is_empty()) {
        0
    } else {
        1
    };
    if p.flags.contains_key("json") {
        return out(json(&results), exit);
    }
    let mut s = String::new();
    for d in &results {
        let chains: Vec<&str> = d.matches.iter().map(|m| m.chain.name()).collect();
        let label = if chains.is_empty() {
            "unknown".to_string()
        } else {
            chains.join(",")
        };
        writeln!(s, "{label:<8} {:?}", d.input).unwrap();
        for m in &d.matches {
            if let Some(note) = &m.note {
                writeln!(s, "         note: {note}").unwrap();
            }
        }
        if let Some(l) = &d.likely {
            writeln!(
                s,
                "         looks like {}: {}: {}",
                l.chain.name(),
                json_name(l.reason),
                l.message
            )
            .unwrap();
        } else if chains.is_empty() {
            writeln!(
                s,
                "         not an address of any supported chain (tron, evm, btc, sol)"
            )
            .unwrap();
        }
    }
    out(s, exit)
}

fn json_name<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn address_gen(args: &[String], entropy: Option<&str>) -> Response {
    let p = match parse(args, &["seed", "format"])
        .and_then(|p| check_flags(&p, &["seed", "format"]).map(|_| p))
    {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    if !p.positional.is_empty() {
        return usage_error("`address gen` takes no positional arguments");
    }
    let format = match format_of(&p) {
        Ok(f) => f,
        Err(e) => return usage_error(&e),
    };
    let account = match p.flags.get("seed").cloned().flatten() {
        Some(seed) => match seed.parse::<u64>() {
            Ok(n) => generate::account_from_seed(n),
            Err(_) => return usage_error("--seed must be a non-negative integer"),
        },
        None => match entropy.map(generate::account_from_entropy) {
            Some(Ok(a)) => a,
            Some(Err(e)) => return input_error(&e),
            None => return input_error("no randomness available: pass --seed <N>"),
        },
    };
    let cases = generate::generate(&account);
    let text = match format {
        Format::Json => json(&cases),
        Format::Csv => {
            let mut s = csv_line(&["id", "kind", "input", "valid_tron_address", "expected"]);
            for c in &cases {
                s += &csv_line(&[
                    &c.id,
                    c.kind,
                    &c.input,
                    if c.valid_tron_address {
                        "true"
                    } else {
                        "false"
                    },
                    c.expected,
                ]);
            }
            s
        }
        Format::Table => {
            let mut s = String::new();
            for c in &cases {
                let flag = if c.valid_tron_address {
                    "valid  "
                } else {
                    "INVALID"
                };
                writeln!(s, "{}  {:<18} {}  {:?}", c.id, c.kind, flag, c.input).unwrap();
                writeln!(s, "        expected: {}", c.expected).unwrap();
            }
            s
        }
    };
    out(text, 0)
}

fn ledger_check(args: &[String], files: &BTreeMap<String, String>) -> Response {
    let p = match parse(args, &[]).and_then(|p| check_flags(&p, &["json"]).map(|_| p)) {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    let [path] = p.positional.as_slice() else {
        return usage_error("`ledger check` takes exactly one CSV file");
    };
    let Some(text) = files.get(path) else {
        return Response {
            need_files: vec![path.clone()],
            ..Default::default()
        };
    };
    let report = match ledger::check_csv(text) {
        Ok(r) => r,
        Err(e) => return input_error(&format!("{path}: {}", e.message)),
    };
    let exit = if report.consistent { 0 } else { 1 };
    if p.flags.contains_key("json") {
        return out(json(&report), exit);
    }
    let mut s = String::new();
    writeln!(
        s,
        "rows: {}   transactions: {}",
        report.rows, report.transactions
    )
    .unwrap();
    writeln!(
        s,
        "transactions with several rows (shared hash): {}",
        report.shared_hash_transactions
    )
    .unwrap();
    writeln!(
        s,
        "timestamps shared by several transactions:    {}",
        report.shared_timestamps
    )
    .unwrap();
    writeln!(
        s,
        "naive row-by-row balance mismatches:           {}",
        report.naive_mismatches.len()
    )
    .unwrap();
    for m in report.naive_mismatches.iter().take(5) {
        writeln!(
            s,
            "  line {} ({}): expected {}, file says {}",
            m.line, m.time, m.expected, m.actual
        )
        .unwrap();
    }
    if report.naive_mismatches.len() > 5 {
        writeln!(s, "  ... {} more", report.naive_mismatches.len() - 5).unwrap();
    }
    if report.consistent {
        writeln!(
            s,
            "\nRESULT: CONSISTENT. All {} transactions chain from {} to {}.",
            report.transactions, report.opening, report.reached
        )
        .unwrap();
        if !report.naive_mismatches.is_empty() {
            writeln!(s, "The naive mismatches come from shared hashes and same-second ordering, not bad data.").unwrap();
        }
    } else {
        writeln!(
            s,
            "\nRESULT: INCONSISTENT. Placed {} of {} transactions from opening balance {}; stuck at balance {}.",
            report.placed, report.transactions, report.opening, report.reached
        )
        .unwrap();
        writeln!(
            s,
            "Likely causes: a missing transfer, a wrong amount, or a token filter on the export."
        )
        .unwrap();
    }
    out(s, exit)
}

fn kyt_cases(args: &[String]) -> Response {
    let p = match parse(args, &["format"]).and_then(|p| check_flags(&p, &["format"]).map(|_| p)) {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    let format = match format_of(&p) {
        Ok(f) => f,
        Err(e) => return usage_error(&e),
    };
    let text = match format {
        Format::Json => json(&cases::KYT),
        Format::Csv => {
            let mut s = csv_line(&["id", "area", "input", "how_to_obtain", "expected", "why"]);
            for c in &cases::KYT {
                s += &csv_line(&[c.id, c.area, c.input, c.how_to_obtain, c.expected, c.why]);
            }
            s
        }
        Format::Table => {
            let mut s = String::new();
            for c in &cases::KYT {
                writeln!(s, "{}  [{}]  {}", c.id, c.area, c.input).unwrap();
                writeln!(s, "        expected: {}", c.expected).unwrap();
            }
            s
        }
    };
    out(text, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> Response {
        run(&Request {
            args: args.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        })
    }

    #[test]
    fn help_and_version() {
        assert_eq!(run_args(&[]).exit, 0);
        assert!(run_args(&["--version"]).stdout.contains(VERSION));
        assert_eq!(run_args(&["bogus"]).exit, 2);
    }

    #[test]
    fn validate_exit_codes() {
        assert_eq!(
            run_args(&["address", "validate", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"]).exit,
            0
        );
        let r = run_args(&["address", "validate", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"]);
        assert_eq!(r.exit, 1);
        assert!(r.stdout.contains("bad_checksum"));
    }

    #[test]
    fn validate_other_chains() {
        let r = run_args(&[
            "address",
            "validate",
            "--chain",
            "evm",
            "0xdAC17F958D2ee523a2206206994597C13D831ec7",
        ]);
        assert_eq!(r.exit, 0, "{}", r.stderr);
        let r = run_args(&[
            "address",
            "validate",
            "--chain=sol",
            "11111111111111111111111111111111",
        ]);
        assert!(r.stdout.contains("note: Solana addresses have no checksum"));
        assert_eq!(
            run_args(&["address", "validate", "--chain", "doge", "x"]).exit,
            2
        );
    }

    #[test]
    fn detect_exit_codes() {
        let r = run_args(&["address", "detect", "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"]);
        assert_eq!(r.exit, 0);
        assert!(r.stdout.starts_with("btc "));
        let r = run_args(&["address", "detect", "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"]);
        assert_eq!(r.exit, 1);
        assert!(r.stdout.contains("looks like tron: bad_checksum"));
    }

    #[test]
    fn gen_needs_seed_or_entropy() {
        assert_eq!(run_args(&["address", "gen"]).exit, 2);
        assert_eq!(run_args(&["address", "gen", "--seed", "1"]).exit, 0);
        assert_eq!(
            run_args(&["address", "gen", "--seed=1", "--format", "csv"])
                .stdout
                .lines()
                .count(),
            9
        );
        let r = run(&Request {
            args: vec!["address".into(), "gen".into()],
            entropy: Some("00".repeat(20)),
            ..Default::default()
        });
        assert_eq!(r.exit, 0);
    }

    #[test]
    fn ledger_asks_for_its_file() {
        let r = run_args(&["ledger", "check", "x.csv"]);
        assert_eq!(r.need_files, vec!["x.csv"]);
        let mut files = BTreeMap::new();
        files.insert(
            "x.csv".to_string(),
            include_str!("../../../testdata/ledger_broken.csv").to_string(),
        );
        let r = run(&Request {
            args: vec!["ledger".into(), "check".into(), "x.csv".into()],
            files,
            entropy: None,
        });
        assert_eq!(r.exit, 1);
        assert!(r.stdout.contains("INCONSISTENT"));
    }

    #[test]
    fn unknown_options_are_rejected() {
        assert_eq!(run_args(&["cases", "--fromat", "csv"]).exit, 2);
        assert_eq!(run_args(&["cases", "--format", "xml"]).exit, 2);
    }
}

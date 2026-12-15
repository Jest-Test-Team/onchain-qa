//! Running-balance reconstruction for exported address ledgers.
//!
//! Exports often carry a "balance after" column that looks broken when read row by row, even
//! when the data is right:
//!
//! 1. A transaction can hold several transfers (a payment and a fee) under one hash; every row of
//!    it shows the balance after the whole transaction.
//! 2. Rows with the same timestamp are not necessarily listed in execution order.
//!
//! [`check_csv`] reports the naive row-by-row view and a reconstruction that groups rows by hash
//! and searches for an order in which every balance follows from the previous one. If none
//! exists, the export really is inconsistent: a missing transfer, a wrong amount, a token filter.

use std::collections::{BTreeSet, HashMap};
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::Serialize;

/// Header aliases seen in exports, English and Traditional Chinese.
const ALIASES: [(&str, &[&str]); 5] = [
    (
        "hash",
        &[
            "tx_hash",
            "hash",
            "transaction",
            "txid",
            "交易哈希",
            "交易雜湊",
        ],
    ),
    (
        "time",
        &["time", "timestamp", "time_utc", "交易時間", "時間"],
    ),
    ("direction", &["direction", "flow", "流向", "方向"]),
    ("amount", &["amount", "value", "交易金額", "金額"]),
    (
        "balance",
        &["balance_after", "balance", "交易後餘額", "餘額"],
    ),
];
const INFLOW: [&str; 4] = ["in", "inflow", "流入", "收入"];
const OUTFLOW: [&str; 4] = ["out", "outflow", "流出", "支出"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LedgerError {
    pub code: &'static str,
    pub message: String,
}

fn fail<T>(code: &'static str, message: impl Into<String>) -> Result<T, LedgerError> {
    Err(LedgerError {
        code,
        message: message.into(),
    })
}

#[derive(Debug, Clone)]
pub struct Row {
    /// 1-based line in the file, header included.
    pub line: usize,
    pub hash: String,
    pub time: String,
    pub sign: i8,
    pub amount: Decimal,
    pub balance: Decimal,
}

#[derive(Debug, Clone)]
pub struct Step {
    pub hash: String,
    pub time: String,
    pub net: Decimal,
    pub after: Decimal,
}

impl Step {
    pub fn before(&self) -> Decimal {
        self.after - self.net
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mismatch {
    pub line: usize,
    pub time: String,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub rows: usize,
    pub transactions: usize,
    pub shared_hash_transactions: usize,
    pub shared_timestamps: usize,
    pub naive_mismatches: Vec<Mismatch>,
    pub consistent: bool,
    pub opening: String,
    pub placed: usize,
    /// Balance after the last placed transaction: the closing balance if consistent.
    pub reached: String,
}

/// Minimal RFC 4180 CSV: quoted fields, doubled quotes, CRLF, a leading BOM.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            (true, '"') => quoted = false,
            (true, c) => field.push(c),
            (false, '"') if field.is_empty() => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut field)),
            (false, '\r') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            (false, c) => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows.retain(|r| r.iter().any(|f| !f.trim().is_empty()));
    rows
}

fn number(s: &str) -> Option<Decimal> {
    Decimal::from_str(&s.trim().replace(',', "")).ok()
}

pub fn load(text: &str) -> Result<Vec<Row>, LedgerError> {
    let table = parse_csv(text);
    if table.len() < 2 {
        return fail("no_rows", "the file has no data rows");
    }
    let header: Vec<String> = table[0].iter().map(|h| h.trim().to_lowercase()).collect();
    let mut idx = HashMap::new();
    for (key, names) in ALIASES {
        let Some(i) = names
            .iter()
            .find_map(|n| header.iter().position(|h| h == &n.to_lowercase()))
        else {
            return fail(
                "missing_column",
                format!(
                    "no column for {key}: expected one of {}. Export the ledger as CSV.",
                    names.join(", ")
                ),
            );
        };
        idx.insert(key, i);
    }
    let cell = |r: &Vec<String>, key: &str| {
        r.get(idx[key])
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };

    let mut rows = Vec::new();
    for (n, r) in table[1..].iter().enumerate() {
        let line = n + 2;
        let dir = cell(r, "direction").to_lowercase();
        let sign = if INFLOW.contains(&dir.as_str()) {
            1
        } else if OUTFLOW.contains(&dir.as_str()) {
            -1
        } else {
            return fail(
                "bad_direction",
                format!("line {line}: unknown direction {dir:?}"),
            );
        };
        let (Some(amount), Some(balance)) =
            (number(&cell(r, "amount")), number(&cell(r, "balance")))
        else {
            return fail(
                "bad_number",
                format!("line {line}: amount or balance is not a number"),
            );
        };
        rows.push(Row {
            line,
            hash: cell(r, "hash"),
            time: cell(r, "time"),
            sign,
            amount,
            balance,
        });
    }
    Ok(rows)
}

fn signed(r: &Row) -> Decimal {
    if r.sign > 0 { r.amount } else { -r.amount }
}

/// Row-by-row check in chronological order (exports are usually newest first).
pub fn naive_mismatches(rows: &[Row]) -> Vec<Mismatch> {
    let ordered: Vec<&Row> = if rows.first().map(|r| &r.time) <= rows.last().map(|r| &r.time) {
        rows.iter().collect()
    } else {
        rows.iter().rev().collect()
    };
    let mut out = Vec::new();
    let mut prev: Option<Decimal> = None;
    for r in ordered {
        if let Some(p) = prev {
            let expected = p + signed(r);
            if expected != r.balance {
                out.push(Mismatch {
                    line: r.line,
                    time: r.time.clone(),
                    expected: expected.normalize().to_string(),
                    actual: r.balance.normalize().to_string(),
                });
            }
        }
        prev = Some(r.balance);
    }
    out
}

/// Groups rows by hash, in order of first appearance.
pub fn steps(rows: &[Row]) -> Result<Vec<Step>, LedgerError> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<&str, Vec<&Row>> = HashMap::new();
    for r in rows {
        if !groups.contains_key(r.hash.as_str()) {
            order.push(r.hash.clone());
        }
        groups.entry(&r.hash).or_default().push(r);
    }
    order
        .into_iter()
        .map(|h| {
            let rs = &groups[h.as_str()];
            let afters: BTreeSet<String> = rs
                .iter()
                .map(|r| r.balance.normalize().to_string())
                .collect();
            if afters.len() != 1 {
                return fail(
                    "conflicting_balance",
                    format!("transaction {h} shows {} different balances", afters.len()),
                );
            }
            Ok(Step {
                time: rs.iter().map(|r| r.time.clone()).min().unwrap_or_default(),
                net: rs.iter().map(|r| signed(r)).sum(),
                after: rs[0].balance,
                hash: h,
            })
        })
        .collect()
}

/// Walks from the opening balance, always taking the earliest step whose balance-before matches.
/// Returns the placed steps in order, the number that could not be placed, and the opening balance.
pub fn reconstruct(all: &[Step]) -> (Vec<Step>, usize, Decimal) {
    let afters: BTreeSet<String> = all
        .iter()
        .map(|s| s.after.normalize().to_string())
        .collect();
    let openings: BTreeSet<String> = all
        .iter()
        .map(|s| s.before().normalize().to_string())
        .filter(|b| !afters.contains(b))
        .collect();
    let opening = if openings.len() == 1 {
        Decimal::from_str(openings.iter().next().unwrap()).expect("normalized decimal")
    } else {
        all.iter()
            .min_by(|a, b| a.time.cmp(&b.time))
            .map(Step::before)
            .unwrap_or_default()
    };

    let mut remaining: Vec<&Step> = all.iter().collect();
    let mut placed: Vec<Step> = Vec::new();
    let mut current = opening;
    while !remaining.is_empty() {
        let Some(pos) = remaining
            .iter()
            .enumerate()
            .filter(|(_, s)| s.before() == current)
            .min_by(|(_, a), (_, b)| a.time.cmp(&b.time))
            .map(|(i, _)| i)
        else {
            break;
        };
        let s = remaining.remove(pos);
        current = s.after;
        placed.push(s.clone());
    }
    (placed, remaining.len(), opening)
}

pub fn check_csv(text: &str) -> Result<Report, LedgerError> {
    let rows = load(text)?;
    let st = steps(&rows)?;
    let shared_hash_transactions = st
        .iter()
        .filter(|s| rows.iter().filter(|r| r.hash == s.hash).count() > 1)
        .count();
    let times: BTreeSet<&String> = st.iter().map(|s| &s.time).collect();
    let shared_timestamps = times
        .iter()
        .filter(|t| st.iter().filter(|s| &&s.time == *t).count() > 1)
        .count();
    let (placed, left, opening) = reconstruct(&st);
    let reached = placed.last().map(|s| s.after).unwrap_or(opening);
    Ok(Report {
        rows: rows.len(),
        transactions: st.len(),
        shared_hash_transactions,
        shared_timestamps,
        naive_mismatches: naive_mismatches(&rows),
        consistent: left == 0,
        opening: opening.normalize().to_string(),
        placed: placed.len(),
        reached: reached.normalize().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const SAMPLE: &str = include_str!("../../../testdata/ledger_sample.csv");
    pub const BROKEN: &str = include_str!("../../../testdata/ledger_broken.csv");

    #[test]
    fn sample_is_consistent_despite_naive_mismatches() {
        let r = check_csv(SAMPLE).unwrap();
        assert!(r.consistent);
        assert_eq!(r.naive_mismatches.len(), 4);
        assert_eq!(
            (
                r.rows,
                r.transactions,
                r.shared_hash_transactions,
                r.shared_timestamps
            ),
            (6, 5, 1, 1)
        );
        assert_eq!((r.opening.as_str(), r.reached.as_str()), ("0", "78.5"));
    }

    #[test]
    fn missing_transfer_is_detected() {
        let r = check_csv(BROKEN).unwrap();
        assert!(!r.consistent);
        assert_eq!((r.placed, r.reached.as_str()), (1, "100"));
    }

    #[test]
    fn chinese_headers_and_quoted_numbers() {
        let csv = "交易哈希,交易時間,流向,交易金額,交易後餘額\nh2,2026-01-01 00:02,流出,\"1,040\",60\nh1,2026-01-01 00:01,流入,1100,1100\n";
        assert!(check_csv(csv).unwrap().consistent);
    }

    #[test]
    fn input_errors() {
        assert_eq!(check_csv("a,b\n").unwrap_err().code, "no_rows");
        assert_eq!(check_csv("x,y\n1,2\n").unwrap_err().code, "missing_column");
        let bad = "tx_hash,time,direction,amount,balance_after\nh,t,sideways,1,1\n";
        assert_eq!(check_csv(bad).unwrap_err().code, "bad_direction");
    }

    #[test]
    fn csv_quotes() {
        assert_eq!(
            parse_csv("a,\"b,\"\"c\"\"\"\r\n1,2"),
            vec![vec!["a", "b,\"c\""], vec!["1", "2"]]
        );
    }
}

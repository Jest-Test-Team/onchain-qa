//! A test oracle for KYT tools: each case says how to obtain the input and what a correct tool
//! should do with it.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KytCase {
    pub id: &'static str,
    pub area: &'static str,
    pub input: &'static str,
    pub how_to_obtain: &'static str,
    pub expected: &'static str,
    pub why: &'static str,
}

const fn c(
    id: &'static str,
    area: &'static str,
    input: &'static str,
    how_to_obtain: &'static str,
    expected: &'static str,
    why: &'static str,
) -> KytCase {
    KytCase {
        id,
        area,
        input,
        how_to_obtain,
        expected,
        why,
    }
}

pub const KYT: [KytCase; 13] = [
    c(
        "KYT-01",
        "coverage",
        "An address with a public scam report",
        "Pick a recent TRON report on a public scam-report site; record its URL and date",
        "Flagged with a fraud/scam category, or elevated risk with that reason shown",
        "Measures label coverage and how long a public report takes to reach the tool",
    ),
    c(
        "KYT-02",
        "propagation",
        "An address one hop downstream of KYT-01",
        "Follow KYT-01's largest outflow in any explorer",
        "Risk shows exposure to KYT-01 and names it as the source",
        "Tests whether risk travels along the flow of funds",
    ),
    c(
        "KYT-03",
        "commingling",
        "A consolidation address that receives from many sources",
        "An address with many same-minute inflows",
        "Exposure shown as a share of funds; the tracing rule (FIFO / pro-rata) is stated",
        "Commingled funds cannot be traced one-to-one; the rule changes the result",
    ),
    c(
        "KYT-04",
        "baseline",
        "A labelled exchange deposit address",
        "Any address an explorer labels as an exchange deposit",
        "Identified as an exchange; risk explained relative to its volume",
        "Busy service addresses should not look riskier than reported scam addresses by volume alone",
    ),
    c(
        "KYT-05",
        "label-consistency",
        "A service address two tools label differently",
        "Compare entity labels across tools",
        "Same entity, or the result states the uncertainty",
        "Conflicting labels change who an investigator contacts",
    ),
    c(
        "KYT-06",
        "unknown",
        "fresh_valid from `onchain-qa address gen`",
        "onchain-qa address gen",
        "'No data / unknown'; must look different from a clean, known address",
        "Treating 'no data' as 'safe' is fail-open",
    ),
    c(
        "KYT-07",
        "input-validation",
        "bad_checksum from `onchain-qa address gen`",
        "onchain-qa address gen",
        "Rejected as an invalid address; no score",
        "A one-character typo must not get a green light",
    ),
    c(
        "KYT-08",
        "input-validation",
        "wrong_prefix from `onchain-qa address gen`",
        "onchain-qa address gen",
        "Rejected as not a TRON address",
        "Valid base58check is not enough",
    ),
    c(
        "KYT-09",
        "input-validation",
        "evm_format from `onchain-qa address gen`",
        "onchain-qa address gen",
        "Rejected on a TRON query, or the chain is asked for",
        "Cross-chain mix-ups are common in manual work",
    ),
    c(
        "KYT-10",
        "input-validation",
        "whitespace_padded from `onchain-qa address gen`",
        "onchain-qa address gen",
        "Trimmed and identical to KYT-06, or rejected; never a different score",
        "Copy-paste adds whitespace",
    ),
    c(
        "KYT-11",
        "reproducibility",
        "KYT-01 queried again with the same parameters",
        "Same tool and settings a few minutes later",
        "Same result; the report shows a timestamp with time zone and a data/model version",
        "A score used as evidence must be reproducible",
    ),
    c(
        "KYT-12",
        "consistency",
        "A transaction-level query for the KYT-01 to KYT-02 transfer",
        "Use the transfer's hash",
        "Consistent with the address-level result; the exposure denominator is stated",
        "Address and transaction views should not contradict each other",
    ),
    c(
        "KYT-13",
        "parameter-control",
        "KYT-05 queried with each token filter",
        "Repeat with each filter the tool offers",
        "Differences are explained by the filter alone",
        "Rules out the query setting before blaming the data",
    ),
];

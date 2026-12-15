//! Edge-case address inputs for testing tracing and KYT tools.
//!
//! The useful inputs are the ones that are *not* real, used addresses. A tool that gives them
//! the same "low risk" result as a clean, known address cannot tell "no data" or "bad input"
//! apart from "checked and clean".

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::tron;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GenCase {
    pub id: String,
    pub kind: &'static str,
    pub input: String,
    pub valid_tron_address: bool,
    pub expected: &'static str,
}

/// Deterministic account id for a seed. The same seed gives the same inputs in every binding.
pub fn account_from_seed(seed: u64) -> [u8; 20] {
    let mut h = Sha256::new();
    h.update(b"onchain-qa/seed/v1:");
    h.update(seed.to_be_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 20];
    out.copy_from_slice(&digest[..20]);
    out
}

/// Parses 20 bytes of caller-supplied randomness, as 40 hex characters.
pub fn account_from_entropy(hex: &str) -> Result<[u8; 20], String> {
    if hex.len() != 40 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("entropy must be 40 hex characters (20 random bytes)".into());
    }
    let mut out = [0u8; 20];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("checked hex");
    }
    Ok(out)
}

fn break_checksum(address: &str) -> String {
    let stem = &address[..address.len() - 1];
    "23456789"
        .chars()
        .map(|c| format!("{stem}{c}"))
        .find(|candidate| candidate != address && !tron::is_valid(candidate))
        .expect("one of eight endings breaks the checksum")
}

pub fn generate(account: &[u8; 20]) -> Vec<GenCase> {
    let fresh = tron::address(account);
    let mut other_prefix = vec![0x42];
    other_prefix.extend_from_slice(account);
    let hex: String = account.iter().map(|b| format!("{b:02x}")).collect();

    let cases: [(&'static str, String, &'static str); 8] = [
        (
            "fresh_valid",
            fresh.clone(),
            "Report 'no data / unknown'. Must NOT look the same as a clean, known address.",
        ),
        (
            "bad_checksum",
            break_checksum(&fresh),
            "Reject as an invalid address. Must not return a risk score.",
        ),
        (
            "wrong_prefix",
            tron::encode_payload(&other_prefix),
            "Reject: valid base58check, but not a TRON mainnet address.",
        ),
        (
            "truncated",
            fresh[..fresh.len() - 1].to_string(),
            "Reject as an invalid address.",
        ),
        (
            "non_base58_char",
            format!("{}0{}", &fresh[..5], &fresh[6..]),
            "Reject: '0' is not in the base58 alphabet.",
        ),
        (
            "lowercased",
            fresh.to_lowercase(),
            "Reject: base58 is case-sensitive, so the checksum fails.",
        ),
        (
            "evm_format",
            format!("0x{hex}"),
            "Reject on a TRON query, or ask for the chain. Must not score it as a TRON address.",
        ),
        (
            "whitespace_padded",
            format!("  {fresh}  "),
            "Either trim and give exactly the fresh_valid result, or reject. Never a different score.",
        ),
    ];
    cases
        .into_iter()
        .enumerate()
        .map(|(i, (kind, input, expected))| GenCase {
            id: format!("GEN-{:02}", i + 1),
            kind,
            valid_tron_address: tron::is_valid(&input),
            input,
            expected,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_fresh_address_is_valid() {
        let cases = generate(&account_from_seed(7));
        let valid: Vec<_> = cases
            .iter()
            .filter(|c| c.valid_tron_address)
            .map(|c| c.kind)
            .collect();
        assert_eq!(valid, ["fresh_valid"]);
    }

    #[test]
    fn seeds_are_deterministic_and_distinct() {
        assert_eq!(
            generate(&account_from_seed(1)),
            generate(&account_from_seed(1))
        );
        assert_ne!(
            generate(&account_from_seed(1))[0].input,
            generate(&account_from_seed(2))[0].input
        );
    }

    #[test]
    fn padded_wraps_fresh() {
        let c = generate(&account_from_seed(3));
        assert_eq!(c[7].input.trim(), c[0].input);
    }

    #[test]
    fn entropy_parsing() {
        assert_eq!(account_from_entropy(&"ab".repeat(20)).unwrap(), [0xab; 20]);
        assert!(account_from_entropy("abc").is_err());
        assert!(account_from_entropy(&"zz".repeat(20)).is_err());
    }
}

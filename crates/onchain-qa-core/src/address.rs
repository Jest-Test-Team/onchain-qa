//! Address validation for every supported chain, and detection of which chain an address
//! belongs to.
//!
//! Each chain module checks its own format; this module adds the checks every chain shares,
//! the messages that say *why* an address is invalid, and [`detect`].

use serde::Serialize;

use crate::chain::Chain;
use crate::{btc, evm, sol, tron};

/// Why an address is not valid. Each chain reports the subset that applies to its format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Empty,
    Whitespace,
    NotBase58,
    NotHex,
    NotBech32,
    MixedCase,
    BadLength,
    WrongPrefix,
    WrongNetwork,
    WrongVariant,
    BadChecksum,
}

/// The result of checking an address: `Ok` carries an optional note about a valid address.
pub type Check = Result<Option<&'static str>, Reason>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Validation {
    pub input: String,
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<&'static str>,
    /// Something to know about a valid address, such as "it has no checksum".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<&'static str>,
}

pub fn check(chain: Chain, input: &str) -> Check {
    if input.is_empty() {
        return Err(Reason::Empty);
    }
    if input.trim() != input {
        return Err(Reason::Whitespace);
    }
    match chain {
        Chain::Tron => tron::check(input).map(|()| None),
        Chain::Evm => evm::check(input),
        Chain::Btc => btc::check(input),
        Chain::Sol => sol::check(input),
    }
}

/// Says why an address is invalid, in the terms of its chain.
pub fn message(chain: Chain, reason: Reason) -> &'static str {
    use Chain::*;
    use Reason::*;
    match (chain, reason) {
        (_, Empty) => "the address is empty",
        (_, Whitespace) => "the address has leading or trailing whitespace",
        (_, NotBase58) => "the address has a character outside the base58 alphabet",
        (Evm, BadChecksum) => "the mixed-case checksum (EIP-55) does not match: likely a typo",
        (_, BadChecksum) => "the checksum does not match: likely a typo",
        (Tron, BadLength) => "the address does not decode to 25 bytes",
        (Tron, WrongPrefix) => "the address is not a TRON mainnet address (prefix 0x41)",
        (Evm, WrongPrefix) => "the address does not start with 0x",
        (Evm, BadLength) => "the address does not have 40 hex digits after 0x",
        (_, NotHex) => "the address has a character that is not a hex digit",
        (Btc, BadLength) => "the address has the wrong length for its type",
        (Btc, WrongPrefix) => {
            "the address is not a Bitcoin mainnet address (unknown version or prefix)"
        }
        (_, WrongNetwork) => "the address is a Bitcoin testnet address, not mainnet",
        (_, NotBech32) => "the address has a character outside the bech32 alphabet",
        (_, MixedCase) => "the address mixes upper and lower case, which bech32 forbids",
        (_, WrongVariant) => {
            "the SegWit address uses the wrong checksum variant (v0 needs Bech32, v1 and later need Bech32m)"
        }
        (Sol, BadLength) => "the address does not decode to 32 bytes",
        (_, WrongPrefix) => "the address has the wrong prefix",
    }
}

pub fn validate(chain: Chain, input: &str) -> Validation {
    let result = check(chain, input);
    let reason = result.err();
    Validation {
        input: input.to_string(),
        valid: reason.is_none(),
        reason,
        message: reason.map(|r| message(chain, r)),
        note: result.ok().flatten(),
    }
}

pub fn is_valid(chain: Chain, input: &str) -> bool {
    check(chain, input).is_ok()
}

/// A chain on which the address is valid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Match {
    pub chain: Chain,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// For an address valid on no chain: the chain it looks like, and why it fails there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Likely {
    pub chain: Chain,
    pub reason: Reason,
    pub message: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Detection {
    pub input: String,
    /// Every chain on which the address is valid. Empty when it is valid nowhere.
    pub matches: Vec<Match>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likely: Option<Likely>,
}

pub const EVM_ANY_CHAIN: &str = "the same address exists on every EVM chain (Ethereum, BNB Smart Chain, Polygon, …): the address alone does not say which";

/// Which chains an address is valid on. When it is valid on none, says which chain it looks
/// like and why it is invalid there, so a typo is reported as a typo, not as "unknown chain".
pub fn detect(input: &str) -> Detection {
    let matches: Vec<Match> = Chain::ALL
        .into_iter()
        .filter_map(|chain| {
            let note = check(chain, input).ok()?;
            let note = match (chain, note) {
                (Chain::Evm, Some(n)) => Some(format!("{EVM_ANY_CHAIN}; {n}")),
                (Chain::Evm, None) => Some(EVM_ANY_CHAIN.to_string()),
                (_, n) => n.map(str::to_string),
            };
            Some(Match { chain, note })
        })
        .collect();
    let likely = if matches.is_empty() {
        looks_like(input).and_then(|chain| {
            let reason = check(chain, input).err()?;
            Some(Likely {
                chain,
                reason,
                message: message(chain, reason),
            })
        })
    } else {
        None
    };
    Detection {
        input: input.to_string(),
        matches,
        likely,
    }
}

/// The chain an address resembles by its shape alone: prefix and length.
fn looks_like(input: &str) -> Option<Chain> {
    let t = input.trim();
    let lower = t.to_ascii_lowercase();
    let len = t.chars().count();
    if lower.starts_with("0x") {
        Some(Chain::Evm)
    } else if lower.starts_with("bc1") || lower.starts_with("tb1") {
        Some(Chain::Btc)
    } else if t.starts_with('T') && (30..=38).contains(&len) {
        Some(Chain::Tron)
    } else if t.starts_with(['1', '3', 'm', 'n', '2']) && (25..=36).contains(&len) {
        Some(Chain::Btc)
    } else if (32..=44).contains(&len) {
        Some(Chain::Sol)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRON_USDT: &str = "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t";
    const EVM_USDT: &str = "0xdAC17F958D2ee523a2206206994597C13D831ec7";
    const BTC_GENESIS: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
    const SOL_TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

    fn chains(input: &str) -> Vec<Chain> {
        detect(input).matches.iter().map(|m| m.chain).collect()
    }

    #[test]
    fn each_address_matches_only_its_own_chain() {
        assert_eq!(chains(TRON_USDT), [Chain::Tron]);
        assert_eq!(chains(EVM_USDT), [Chain::Evm]);
        assert_eq!(chains(BTC_GENESIS), [Chain::Btc]);
        assert_eq!(chains(SOL_TOKEN_PROGRAM), [Chain::Sol]);
        assert_eq!(
            chains("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
            [Chain::Btc]
        );
    }

    #[test]
    fn evm_match_says_the_chain_is_ambiguous() {
        let d = detect(EVM_USDT);
        assert_eq!(d.matches[0].note.as_deref(), Some(EVM_ANY_CHAIN));
        let lower = detect(&EVM_USDT.to_lowercase());
        assert!(
            lower.matches[0]
                .note
                .as_ref()
                .unwrap()
                .contains("no EIP-55")
        );
    }

    #[test]
    fn typos_are_reported_against_the_chain_they_resemble() {
        let typo = format!("{}u", &TRON_USDT[..TRON_USDT.len() - 1]);
        let d = detect(&typo);
        assert!(d.matches.is_empty());
        let likely = d.likely.unwrap();
        assert_eq!(
            (likely.chain, likely.reason),
            (Chain::Tron, Reason::BadChecksum)
        );

        let evm_typo = EVM_USDT.replace('d', "D");
        let likely = detect(&evm_typo).likely.unwrap();
        assert_eq!(
            (likely.chain, likely.reason),
            (Chain::Evm, Reason::BadChecksum)
        );

        let padded = detect(&format!(" {BTC_GENESIS}"));
        assert!(padded.matches.is_empty());
        assert_eq!(padded.likely.unwrap().reason, Reason::Whitespace);

        assert_eq!(detect("hello").likely, None);
        assert_eq!(detect("").likely, None);
    }

    #[test]
    fn tron_messages_are_unchanged() {
        let v = validate(Chain::Tron, "T0abc");
        assert_eq!(
            v.message,
            Some("the address has a character outside the base58 alphabet")
        );
        assert_eq!(v.note, None);
    }
}

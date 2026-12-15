//! TRON base58check addresses.

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::base58;

/// Mainnet address prefix: every TRON address starts with `T`.
pub const PREFIX: u8 = 0x41;

pub fn checksum(payload: &[u8]) -> [u8; 4] {
    let h = Sha256::digest(Sha256::digest(payload));
    [h[0], h[1], h[2], h[3]]
}

/// Base58check-encodes a payload (prefix byte + 20-byte account id).
pub fn encode_payload(payload: &[u8]) -> String {
    let mut raw = payload.to_vec();
    raw.extend_from_slice(&checksum(payload));
    base58::encode(&raw)
}

/// The mainnet address of a 20-byte account id.
pub fn address(account: &[u8; 20]) -> String {
    let mut payload = vec![PREFIX];
    payload.extend_from_slice(account);
    encode_payload(&payload)
}

/// Why an address is not valid. The order is the order of the checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Empty,
    Whitespace,
    NotBase58,
    BadLength,
    WrongPrefix,
    BadChecksum,
}

impl Reason {
    pub fn message(self) -> &'static str {
        match self {
            Reason::Empty => "the address is empty",
            Reason::Whitespace => "the address has leading or trailing whitespace",
            Reason::NotBase58 => "the address has a character outside the base58 alphabet",
            Reason::BadLength => "the address does not decode to 25 bytes",
            Reason::WrongPrefix => "the address is not a TRON mainnet address (prefix 0x41)",
            Reason::BadChecksum => "the checksum does not match: likely a typo",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Validation {
    pub input: String,
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<&'static str>,
}

pub fn check(input: &str) -> Result<(), Reason> {
    if input.is_empty() {
        return Err(Reason::Empty);
    }
    if input.trim() != input {
        return Err(Reason::Whitespace);
    }
    let raw = base58::decode(input).ok_or(Reason::NotBase58)?;
    if raw.len() != 25 {
        return Err(Reason::BadLength);
    }
    if raw[0] != PREFIX {
        return Err(Reason::WrongPrefix);
    }
    if checksum(&raw[..21]) != raw[21..] {
        return Err(Reason::BadChecksum);
    }
    Ok(())
}

pub fn validate(input: &str) -> Validation {
    let reason = check(input).err();
    Validation {
        input: input.to_string(),
        valid: reason.is_none(),
        reason,
        message: reason.map(Reason::message),
    }
}

pub fn is_valid(input: &str) -> bool {
    check(input).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The USDT (TRC-20) token contract: a well-known public address.
    const USDT: &str = "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t";

    #[test]
    fn public_address_is_valid() {
        assert!(is_valid(USDT));
    }

    #[test]
    fn reasons() {
        let typo = format!("{}u", &USDT[..USDT.len() - 1]);
        assert_eq!(check(""), Err(Reason::Empty));
        assert_eq!(check(&format!(" {USDT}")), Err(Reason::Whitespace));
        assert_eq!(check("T0abc"), Err(Reason::NotBase58));
        assert_eq!(check(&USDT[..30]), Err(Reason::BadLength));
        assert_eq!(check(&typo), Err(Reason::BadChecksum));
        let mut other = vec![0x42];
        other.extend_from_slice(&[7; 20]);
        assert_eq!(check(&encode_payload(&other)), Err(Reason::WrongPrefix));
    }

    #[test]
    fn address_round_trip() {
        let a = address(&[9; 20]);
        assert!(a.starts_with('T'));
        assert_eq!(a.len(), 34);
        assert!(is_valid(&a));
    }
}

//! TRON base58check addresses.

use sha2::{Digest, Sha256};

use crate::address::{self, Reason, Validation};
use crate::base58;
use crate::chain::Chain;

/// Mainnet address prefix: every TRON address starts with `T`.
pub const PREFIX: u8 = 0x41;

/// The base58check checksum: the first 4 bytes of a double SHA-256. Bitcoin uses the same one.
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

/// Checks a TRON address. The order of the checks decides which reason is reported.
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

/// Validates a TRON address: the same as [`address::validate`] with [`Chain::Tron`].
pub fn validate(input: &str) -> Validation {
    address::validate(Chain::Tron, input)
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

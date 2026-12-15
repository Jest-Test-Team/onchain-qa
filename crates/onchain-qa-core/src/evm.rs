//! EVM addresses: `0x` + 40 hex digits, with the EIP-55 mixed-case checksum.
//!
//! The same address is valid on every EVM chain (Ethereum, BNB Smart Chain, Polygon, …), so an
//! address alone never says which chain it is on. An address written in one case (all lower or
//! all upper) carries no checksum at all: it is valid, but a typo in it cannot be detected.

use sha3::{Digest, Keccak256};

use crate::address::{Check, Reason};

pub const NO_CHECKSUM: &str = "no EIP-55 checksum (all one case): a typo would not be detected";

/// The EIP-55 form of a 20-byte account: hex letters are upper-case where the Keccak-256 hash
/// of the lower-case hex has a nibble of 8 or more.
pub fn checksum_address(account: &[u8; 20]) -> String {
    let lower: String = account.iter().map(|b| format!("{b:02x}")).collect();
    let hash = Keccak256::digest(lower.as_bytes());
    let body: String = lower
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let nibble = if i % 2 == 0 {
                hash[i / 2] >> 4
            } else {
                hash[i / 2] & 0x0f
            };
            if c.is_ascii_alphabetic() && nibble >= 8 {
                c.to_ascii_uppercase()
            } else {
                c
            }
        })
        .collect();
    format!("0x{body}")
}

pub fn check(input: &str) -> Check {
    let body = input.strip_prefix("0x").ok_or(Reason::WrongPrefix)?;
    if !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Reason::NotHex);
    }
    if body.len() != 40 {
        return Err(Reason::BadLength);
    }
    let has_lower = body.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = body.bytes().any(|b| b.is_ascii_uppercase());
    if !(has_lower && has_upper) {
        return Ok(Some(NO_CHECKSUM));
    }
    let mut account = [0u8; 20];
    for (i, a) in account.iter_mut().enumerate() {
        *a = u8::from_str_radix(&body[2 * i..2 * i + 2], 16).expect("checked hex");
    }
    if checksum_address(&account)[2..] != *body {
        return Err(Reason::BadChecksum);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The examples in EIP-55 itself.
    const EIP55: [&str; 4] = [
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
    ];

    fn account(addr: &str) -> [u8; 20] {
        let mut out = [0u8; 20];
        for (i, o) in out.iter_mut().enumerate() {
            *o = u8::from_str_radix(&addr[2 + 2 * i..4 + 2 * i], 16).unwrap();
        }
        out
    }

    #[test]
    fn eip55_examples() {
        for a in EIP55 {
            assert_eq!(checksum_address(&account(a)), a);
            assert_eq!(check(a), Ok(None), "{a}");
        }
    }

    #[test]
    fn one_case_is_valid_without_a_checksum() {
        let a = EIP55[0];
        assert_eq!(check(&a.to_lowercase()), Ok(Some(NO_CHECKSUM)));
        assert_eq!(
            check(&format!("0x{}", a[2..].to_uppercase())),
            Ok(Some(NO_CHECKSUM))
        );
    }

    #[test]
    fn reasons() {
        let a = EIP55[0];
        assert_eq!(check(&a[2..]), Err(Reason::WrongPrefix));
        assert_eq!(check(&format!("0X{}", &a[2..])), Err(Reason::WrongPrefix));
        assert_eq!(check(&a[..41]), Err(Reason::BadLength));
        assert_eq!(check(&format!("{}g", &a[..41])), Err(Reason::NotHex));
        // One letter's case flipped: the checksum catches it.
        assert_eq!(check(&a.replacen('a', "A", 1)), Err(Reason::BadChecksum));
    }
}

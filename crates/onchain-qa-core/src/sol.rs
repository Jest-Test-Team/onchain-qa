//! Solana addresses: base58 of a 32-byte public key.
//!
//! There is no checksum, so a typo almost always gives another valid address. Validation can
//! only say the text is well-formed; showing the address back to the user is the only defence.

use crate::address::{Check, Reason};
use crate::base58;

pub const NO_CHECKSUM: &str =
    "Solana addresses have no checksum: a typo usually gives another valid address";

pub fn check(input: &str) -> Check {
    let raw = base58::decode(input).ok_or(Reason::NotBase58)?;
    if raw.len() != 32 {
        return Err(Reason::BadLength);
    }
    Ok(Some(NO_CHECKSUM))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_addresses_are_valid() {
        for a in [
            "11111111111111111111111111111111",
            "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
            "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
        ] {
            assert_eq!(check(a), Ok(Some(NO_CHECKSUM)), "{a}");
        }
    }

    #[test]
    fn a_typo_is_still_valid() {
        assert!(check("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DB").is_ok());
    }

    #[test]
    fn reasons() {
        assert_eq!(check("Tokenkeg0feZy"), Err(Reason::NotBase58));
        assert_eq!(
            check("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"),
            Err(Reason::BadLength)
        );
    }
}

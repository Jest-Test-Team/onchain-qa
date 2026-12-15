//! Bitcoin mainnet addresses: legacy base58check (`1…` P2PKH, `3…` P2SH) and SegWit
//! (`bc1q…` v0 in Bech32, `bc1p…` v1 Taproot and later in Bech32m).

use crate::address::{Check, Reason};
use crate::bech32::{self, DecodeError, Variant};
use crate::{base58, tron};

const P2PKH: u8 = 0x00;
const P2SH: u8 = 0x05;
const TESTNET_P2PKH: u8 = 0x6f;
const TESTNET_P2SH: u8 = 0xc4;

pub fn check(input: &str) -> Check {
    let lower = input.to_ascii_lowercase();
    if lower.starts_with("bc1") || lower.starts_with("tb1") {
        segwit(input)
    } else {
        legacy(input)
    }
}

fn legacy(input: &str) -> Check {
    let raw = base58::decode(input).ok_or(Reason::NotBase58)?;
    if raw.len() != 25 {
        return Err(Reason::BadLength);
    }
    match raw[0] {
        P2PKH | P2SH => {}
        TESTNET_P2PKH | TESTNET_P2SH => return Err(Reason::WrongNetwork),
        _ => return Err(Reason::WrongPrefix),
    }
    if tron::checksum(&raw[..21]) != raw[21..] {
        return Err(Reason::BadChecksum);
    }
    Ok(None)
}

fn segwit(input: &str) -> Check {
    let (hrp, data, variant) = bech32::decode(input).map_err(|e| match e {
        DecodeError::MixedCase => Reason::MixedCase,
        DecodeError::InvalidChar => Reason::NotBech32,
        DecodeError::BadLength => Reason::BadLength,
        DecodeError::BadChecksum => Reason::BadChecksum,
    })?;
    let (&version, program) = data.split_first().ok_or(Reason::BadLength)?;
    if version > 16 {
        return Err(Reason::WrongPrefix);
    }
    let program = bech32::convert_bits(program, 5, 8, false).ok_or(Reason::BadLength)?;
    if !(2..=40).contains(&program.len()) || (version == 0 && ![20, 32].contains(&program.len())) {
        return Err(Reason::BadLength);
    }
    let required = if version == 0 {
        Variant::Bech32
    } else {
        Variant::Bech32m
    };
    if variant != required {
        return Err(Reason::WrongVariant);
    }
    if hrp != "bc" {
        return Err(Reason::WrongNetwork);
    }
    Ok(None)
}

/// The legacy (`1…`) address of a 20-byte public key hash.
pub fn p2pkh(hash: &[u8; 20]) -> String {
    let mut payload = vec![P2PKH];
    payload.extend_from_slice(hash);
    tron::encode_payload(&payload)
}

/// A SegWit address on `hrp` ("bc" mainnet, "tb" testnet) for a witness program.
pub fn segwit_address(hrp: &str, version: u8, program: &[u8], variant: Variant) -> String {
    let mut data = vec![version];
    data.extend(bech32::convert_bits(program, 8, 5, true).expect("8-bit input"));
    bech32::encode(hrp, &data, variant)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Well-known public addresses: the genesis block reward and a P2WPKH example.
    const GENESIS: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
    const P2WPKH: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

    #[test]
    fn public_addresses_are_valid() {
        assert_eq!(check(GENESIS), Ok(None));
        assert_eq!(check(P2WPKH), Ok(None));
        assert_eq!(check(&P2WPKH.to_uppercase()), Ok(None));
        assert_eq!(check("3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy"), Ok(None));
        // A Taproot (v1, Bech32m) example from BIP 350.
        assert_eq!(
            check("bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0"),
            Ok(None)
        );
    }

    /// Expected strings computed with an independent implementation (the `bech32` npm package).
    #[test]
    fn encodings_match_a_reference_implementation() {
        assert_eq!(
            segwit_address("bc", 0, &[7; 20], Variant::Bech32),
            "bc1qqurswpc8qurswpc8qurswpc8qurswpc89fe3yv"
        );
        assert_eq!(
            segwit_address("tb", 0, &[7; 20], Variant::Bech32),
            "tb1qqurswpc8qurswpc8qurswpc8qurswpc800zzll"
        );
        assert_eq!(
            segwit_address("bc", 1, &[9; 32], Variant::Bech32m),
            "bc1ppyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysd7rjmy"
        );
        assert_eq!(
            segwit_address("bc", 1, &[9; 32], Variant::Bech32),
            "bc1ppyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysjzgfpyysczn77x"
        );
    }

    #[test]
    fn constructed_addresses_round_trip() {
        let hash = [7u8; 20];
        assert_eq!(check(&p2pkh(&hash)), Ok(None));
        let v0 = segwit_address("bc", 0, &hash, Variant::Bech32);
        assert!(v0.starts_with("bc1q"));
        assert_eq!(check(&v0), Ok(None));
        let taproot = segwit_address("bc", 1, &[9; 32], Variant::Bech32m);
        assert!(taproot.starts_with("bc1p"));
        assert_eq!(check(&taproot), Ok(None));
    }

    #[test]
    fn reasons() {
        let typo = format!("{}b", &GENESIS[..GENESIS.len() - 1]);
        assert_eq!(check(&typo), Err(Reason::BadChecksum));
        assert_eq!(
            check("1A1zP1eP5QGefi2DMPTfTL5SLmv7Div0Na"),
            Err(Reason::NotBase58)
        );
        assert_eq!(check(&GENESIS[..20]), Err(Reason::BadLength));

        let mut testnet = vec![TESTNET_P2PKH];
        testnet.extend_from_slice(&[7; 20]);
        assert_eq!(
            check(&tron::encode_payload(&testnet)),
            Err(Reason::WrongNetwork)
        );
        assert_eq!(
            check(&segwit_address("tb", 0, &[7; 20], Variant::Bech32)),
            Err(Reason::WrongNetwork)
        );
        assert_eq!(
            check(&segwit_address("bc", 1, &[9; 32], Variant::Bech32)),
            Err(Reason::WrongVariant)
        );
        assert_eq!(
            check(&segwit_address("bc", 0, &[7; 20], Variant::Bech32m)),
            Err(Reason::WrongVariant)
        );
        assert_eq!(
            check(&format!("BC{}", &P2WPKH[2..])),
            Err(Reason::MixedCase)
        );
        let bad = format!("{}p", &P2WPKH[..P2WPKH.len() - 1]);
        assert_eq!(check(&bad), Err(Reason::BadChecksum));
        assert_eq!(
            check(&segwit_address("bc", 0, &[7; 25], Variant::Bech32)),
            Err(Reason::BadLength)
        );
    }
}

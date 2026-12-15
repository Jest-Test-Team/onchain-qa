//! Bech32 (BIP 173) and Bech32m (BIP 350), as used by SegWit Bitcoin addresses.

pub const CHARSET: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

const GENERATOR: [u32; 5] = [
    0x3b6a_57b2,
    0x2650_8e6d,
    0x1ea1_19fa,
    0x3d42_33dd,
    0x2a14_62b3,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Bech32,
    Bech32m,
}

impl Variant {
    fn constant(self) -> u32 {
        match self {
            Variant::Bech32 => 1,
            Variant::Bech32m => 0x2bc8_30a3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    MixedCase,
    InvalidChar,
    BadLength,
    BadChecksum,
}

fn polymod(values: &[u8]) -> u32 {
    let mut chk: u32 = 1;
    for &v in values {
        let top = chk >> 25;
        chk = ((chk & 0x01ff_ffff) << 5) ^ u32::from(v);
        for (i, g) in GENERATOR.iter().enumerate() {
            if (top >> i) & 1 == 1 {
                chk ^= g;
            }
        }
    }
    chk
}

fn hrp_expand(hrp: &str) -> Vec<u8> {
    let mut out: Vec<u8> = hrp.bytes().map(|b| b >> 5).collect();
    out.push(0);
    out.extend(hrp.bytes().map(|b| b & 31));
    out
}

/// Encodes 5-bit `data` under `hrp`, appending the checksum of the given variant.
pub fn encode(hrp: &str, data: &[u8], variant: Variant) -> String {
    let mut values = hrp_expand(hrp);
    values.extend_from_slice(data);
    values.extend_from_slice(&[0; 6]);
    let pm = polymod(&values) ^ variant.constant();
    let mut out = format!("{hrp}1");
    out.extend(data.iter().map(|&d| CHARSET[d as usize] as char));
    out.extend((0..6).map(|i| CHARSET[((pm >> (5 * (5 - i))) & 31) as usize] as char));
    out
}

/// Decodes a bech32 or bech32m string into its human-readable part, the 5-bit data without the
/// checksum, and the variant whose checksum matched.
pub fn decode(text: &str) -> Result<(String, Vec<u8>, Variant), DecodeError> {
    let has_lower = text.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = text.bytes().any(|b| b.is_ascii_uppercase());
    if has_lower && has_upper {
        return Err(DecodeError::MixedCase);
    }
    let text = text.to_ascii_lowercase();
    if !text.bytes().all(|b| (33..=126).contains(&b)) {
        return Err(DecodeError::InvalidChar);
    }
    let sep = text.rfind('1').ok_or(DecodeError::InvalidChar)?;
    if sep == 0 || sep + 7 > text.len() || text.len() > 90 {
        return Err(DecodeError::BadLength);
    }
    let hrp = &text[..sep];
    let data = text[sep + 1..]
        .bytes()
        .map(|c| CHARSET.iter().position(|&x| x == c).map(|p| p as u8))
        .collect::<Option<Vec<u8>>>()
        .ok_or(DecodeError::InvalidChar)?;
    let mut values = hrp_expand(hrp);
    values.extend_from_slice(&data);
    let variant = match polymod(&values) {
        c if c == Variant::Bech32.constant() => Variant::Bech32,
        c if c == Variant::Bech32m.constant() => Variant::Bech32m,
        _ => return Err(DecodeError::BadChecksum),
    };
    Ok((hrp.to_string(), data[..data.len() - 6].to_vec(), variant))
}

/// Regroups bits, e.g. 8-bit bytes into 5-bit groups. Without `pad`, leftover bits must be zero
/// and fewer than `from`, or the input is rejected.
pub fn convert_bits(data: &[u8], from: u32, to: u32, pad: bool) -> Option<Vec<u8>> {
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    let max = (1u32 << to) - 1;
    let mut out = Vec::new();
    for &v in data {
        let v = u32::from(v);
        if v >> from != 0 {
            return None;
        }
        acc = (acc << from) | v;
        bits += from;
        while bits >= to {
            bits -= to;
            out.push(((acc >> bits) & max) as u8);
        }
    }
    if pad {
        if bits > 0 {
            out.push(((acc << (to - bits)) & max) as u8);
        }
    } else if bits >= from || (acc << (to - bits)) & max != 0 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_both_variants() {
        let data = convert_bits(&[0xab; 20], 8, 5, true).unwrap();
        for v in [Variant::Bech32, Variant::Bech32m] {
            let s = encode("bc", &data, v);
            assert_eq!(decode(&s), Ok(("bc".to_string(), data.clone(), v)));
            assert_eq!(decode(&s.to_uppercase()).unwrap().2, v);
        }
    }

    #[test]
    fn every_single_substitution_is_caught() {
        let s = encode("bc", &[0, 1, 2, 3, 4, 5, 6, 7], Variant::Bech32);
        for i in 3..s.len() {
            for &c in CHARSET {
                let mut b = s.clone().into_bytes();
                if b[i] == c {
                    continue;
                }
                b[i] = c;
                let t = String::from_utf8(b).unwrap();
                assert_eq!(decode(&t), Err(DecodeError::BadChecksum), "{t}");
            }
        }
    }

    #[test]
    fn errors() {
        assert_eq!(decode("bc1Qqqqqqqq"), Err(DecodeError::MixedCase));
        assert_eq!(decode("bc1qqqbqqqq"), Err(DecodeError::InvalidChar));
        assert_eq!(decode("bc1qqqqq"), Err(DecodeError::BadLength));
        assert_eq!(convert_bits(&[0xff], 8, 5, false), None);
    }
}

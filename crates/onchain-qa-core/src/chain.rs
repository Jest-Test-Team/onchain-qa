//! The chains whose addresses this crate understands.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Chain {
    /// TRON mainnet: base58check, prefix 0x41.
    Tron,
    /// Ethereum and every EVM chain (BNB Smart Chain, Polygon, …): `0x` + 40 hex digits, EIP-55.
    Evm,
    /// Bitcoin mainnet: legacy base58check (`1…`, `3…`) and SegWit bech32/bech32m (`bc1…`).
    Btc,
    /// Solana: base58 of a 32-byte public key, no checksum.
    Sol,
}

impl Chain {
    /// Every chain, in the order results are reported.
    pub const ALL: [Chain; 4] = [Chain::Tron, Chain::Evm, Chain::Btc, Chain::Sol];

    /// The short name used in JSON and on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Chain::Tron => "tron",
            Chain::Evm => "evm",
            Chain::Btc => "btc",
            Chain::Sol => "sol",
        }
    }

    /// Parses a chain name. A few common names are accepted for each chain.
    pub fn parse(text: &str) -> Result<Chain, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tron" | "trx" => Ok(Chain::Tron),
            "evm" | "eth" | "ethereum" | "bsc" | "polygon" => Ok(Chain::Evm),
            "btc" | "bitcoin" => Ok(Chain::Btc),
            "sol" | "solana" => Ok(Chain::Sol),
            _ => Err(format!("unknown chain {text:?}: use tron, evm, btc or sol")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for c in Chain::ALL {
            assert_eq!(Chain::parse(c.name()), Ok(c));
        }
        assert_eq!(Chain::parse(" Ethereum "), Ok(Chain::Evm));
        assert!(Chain::parse("doge").is_err());
    }
}

//! QA toolkit for blockchain tracing and KYT (Know Your Transaction) tools.
//!
//! - [`tron`]: TRON address validation that says *why* an address is invalid.
//! - [`generate`]: edge-case inputs with the behaviour a correct tool should show.
//! - [`ledger`]: reconstructs an exported ledger's running balance, telling real gaps from rows
//!   that only look wrong (shared transaction hashes, same-second ordering).
//! - [`cases`]: a test oracle of KYT test cases.
//! - [`cli`]: the command-line interface, shared by the Rust, npm and Go CLIs so that all three
//!   print exactly the same output.
//! - [`api`]: the JSON operations exposed through WebAssembly.
//!
//! Everything is deterministic and does no I/O: callers pass file contents and randomness in.

pub mod api;
pub mod base58;
pub mod cases;
pub mod cli;
pub mod generate;
pub mod ledger;
pub mod tron;

/// Crate version, reported by every binding.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

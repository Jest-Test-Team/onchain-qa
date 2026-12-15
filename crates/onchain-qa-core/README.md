# onchain-qa-core

The core of [onchain-qa](https://github.com/Jest-Test-Team/onchain-qa): test inputs and checks for QA
of blockchain tracing and KYT tools.

- `address`: address validation for TRON, EVM chains, Bitcoin and Solana that says why an address
  is invalid, and `detect`, which says which chain an address belongs to
- `generate`: edge-case inputs with the behaviour a correct tool should show
- `ledger`: running-balance reconstruction for exported address ledgers
- `cases`: a KYT test oracle
- `cli`: the `onchain-qa` command line, shared by the Rust, npm and Go builds

No I/O: callers pass file contents and randomness in. The command-line tool is the
[`onchain-qa`](https://crates.io/crates/onchain-qa) crate.

License: Apache-2.0

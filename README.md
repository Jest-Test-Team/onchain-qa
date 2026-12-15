# onchain-qa

**English** | [中文](README.zh-TW.md)

A test kit for checking whether crypto risk-checking tools give correct answers, shipped as a Rust crate,
an npm package and a Go module that give byte-identical results.

## What problem does this solve?

When an exchange or a bank receives crypto, it pastes the sender's wallet address into a **KYT tool**
(Know Your Transaction). The tool answers something like "low risk" or "high risk: linked to a scam".
Think of it as a credit check for wallet addresses.

That answer decides what happens to real money: a wrong *low risk* lets stolen funds through, a wrong
*high risk* freezes an honest customer. But nobody outside the vendor can see how these tools work inside.
So you test them the way you grade an exam: **ask questions whose answers you already know**, and compare.
This toolkit provides those questions, the correct answers, and checks for the results.

In a [study of three KYT tools](https://github.com/estateangela/onchain-analytics-qa-kit), one tool answered
*"low risk, 100"* for a real known address, for a brand-new address that had never been used, and for an
address with a typo in it. The correct answers were "its real risk", "no data" and "invalid address".
`onchain-qa address gen` produces exactly these kinds of inputs.

| Command | In plain words |
|---|---|
| `address gen` | 8 tricky test addresses, and what a correct tool should answer for each |
| `address validate` | Is this address valid on TRON, an EVM chain, Bitcoin or Solana? If not, why? |
| `address detect` | Which chain is this address on? For a typo: which chain it looks like, and what is wrong |
| `ledger check` | Does an exported transaction history add up, or is something missing? |
| `cases` | A checklist of 13 test cases for KYT tools |

The [npm package README](npm/README.md) explains every command in detail, in English and Chinese.

## What it does

```console
$ onchain-qa address gen --seed 7
GEN-01  fresh_valid        valid    "T…"
        expected: Report 'no data / unknown'. Must NOT look the same as a clean, known address.
GEN-02  bad_checksum       INVALID  "T…"
        expected: Reject as an invalid address. Must not return a risk score.
…

$ onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
INVALID  "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"  bad_checksum: the checksum does not match: likely a typo

$ onchain-qa ledger check export.csv
rows: 34   transactions: 27
transactions with several rows (shared hash): 7
naive row-by-row balance mismatches:           32
…
RESULT: CONSISTENT. All 27 transactions chain from 0 to 792.909803.
The naive mismatches come from shared hashes and same-second ordering, not bad data.

$ onchain-qa cases            # the KYT test oracle: 13 cases with expected behaviour
```

| Command | Purpose | Exit code |
|---|---|---|
| `address gen [--seed N] [--format table\|csv\|json]` | Eight edge-case TRON inputs (fresh, bad checksum, wrong prefix, EVM format, …), each with the behaviour a correct tool should show | 0 |
| `address validate <ADDR>... [--chain C] [--json]` | Validates addresses on `tron` (default), `evm`, `btc` or `sol`, and says *why* one is invalid | 1 if any is invalid |
| `address detect <ADDR>... [--json]` | Which chains an address is valid on; for an invalid one, the chain it looks like and why | 1 if any matches no chain |
| `ledger check <FILE.csv> [--json]` | Reconstructs an exported ledger's running balance, telling real gaps from rows that only look wrong. Reads English and Traditional Chinese headers | 1 if inconsistent |
| `cases [--format table\|csv\|json]` | The KYT test oracle | 0 |

## Install

[![npm](https://img.shields.io/npm/v/onchain-qa)](https://www.npmjs.com/package/onchain-qa)
[![crates.io](https://img.shields.io/crates/v/onchain-qa)](https://crates.io/crates/onchain-qa)
[![Go Reference](https://pkg.go.dev/badge/github.com/Jest-Test-Team/onchain-qa/go.svg)](https://pkg.go.dev/github.com/Jest-Test-Team/onchain-qa/go)

```bash
npm install -g onchain-qa                                        # Node 20+
cargo install onchain-qa                                         # Rust
go install github.com/Jest-Test-Team/onchain-qa/go/cmd/onchain-qa@latest   # Go
```

npm releases carry [provenance](https://docs.npmjs.com/generating-provenance-statements): `npm audit signatures`
checks that a release was built by this repository's release workflow.

As a library:

```js
import { validateAddress, checkLedgerCsv } from "onchain-qa";
validateAddress("TR7N…").reason; // "bad_checksum"
```

```go
q, _ := onchainqa.New(ctx)
report, _ := q.CheckLedgerCSV(ctx, csv)
```

```rust
let report = onchain_qa_core::ledger::check_csv(&csv)?;
```

## How it is built

```
                 crates/onchain-qa-core  (all logic, including CLI parsing and output)
                 │                │                     │
        crates/onchain-qa   crates/onchain-qa-wasm ──► onchain_qa.wasm
        (Rust binary)                                   │              │
                                                   npm/ (Node,      go/ (Go, wazero,
                                                   no dependencies)  no cgo)
```

- **One implementation.** The logic is written once in Rust. Node and Go load the same WebAssembly
  module through a small JSON ABI (`oqa_alloc` / `oqa_free` / `oqa_call`).
- **The CLI lives in the core too.** Hosts only read files and supply randomness, so the three CLIs
  print the same bytes.
- **Held to it in CI.** [`testdata/vectors.json`](testdata/vectors.json) holds golden results that the
  Rust, npm and Go test suites all check; `scripts/cli-parity.sh` diffs the three CLIs' stdout, stderr
  and exit codes; and CI rebuilds the WASM module on Linux and fails if the committed bytes differ. macOS builds differ
  by a few hundred bytes, so the committed module is always CI's build (`scripts/fetch-ci-wasm.sh`).

## Development

```bash
cargo test --workspace                     # Rust (Rust 1.100, see rust-toolchain.toml)
scripts/build-wasm.sh                      # rebuild npm/ and go/onchain_qa.wasm (for local testing)
scripts/fetch-ci-wasm.sh                   # after pushing: fetch CI's Linux build, the one to commit
(cd npm && npm test)                       # Node
(cd go && go test -race ./...)             # Go
scripts/cli-parity.sh                      # all three CLIs agree
ONCHAIN_QA_UPDATE_VECTORS=1 cargo test -p onchain-qa-core --test vectors   # after an intended change
```

Releases: [docs/RELEASING.md](docs/RELEASING.md).

## Background

This productises a manual study of tracing and KYT tools on a public scam report:
[estateangela/onchain-analytics-qa-kit](https://github.com/estateangela/onchain-analytics-qa-kit)
(method, anonymised findings). The fresh-address and bad-checksum inputs come from there: in that
study, a KYT tool gave both the same *low risk* result as an active, known address.

## License

Apache-2.0

# onchain-qa

[![npm](https://img.shields.io/npm/v/onchain-qa)](https://www.npmjs.com/package/onchain-qa)
[![ci](https://github.com/Jest-Test-Team/onchain-qa/actions/workflows/ci.yml/badge.svg)](https://github.com/Jest-Test-Team/onchain-qa/actions/workflows/ci.yml)
[![license](https://img.shields.io/npm/l/onchain-qa)](LICENSE)

A QA toolkit for **blockchain tracing and KYT (Know Your Transaction) tools**, for Node.js 20+.
It generates edge-case TRON addresses together with the behaviour a correct tool should show for each,
validates addresses and explains why one is invalid, checks the running balance of an exported ledger,
and ships a KYT test oracle.

> 鏈上金流追蹤與 KYT 工具的 QA 工具包：產生地址邊界測試輸入、驗證地址、檢查匯出流水的餘額鏈、提供 KYT 測試案例。

- **No dependencies.** The logic is a Rust core compiled to WebAssembly and loaded with Node's built-in
  `WebAssembly` API.
- **Same results everywhere.** The npm package, the Rust crate and the Go module run the same core and
  are checked against the same golden test vectors in CI.
- **Typed.** TypeScript declarations are included.
- **Verifiable.** Releases are published from GitHub Actions with
  [provenance](https://docs.npmjs.com/generating-provenance-statements).

## Why

A KYT result gates real money: a wrong *low risk* lets scam funds through, a wrong *high risk* freezes an
honest customer. These tools are black boxes to their users, so they have to be tested from the outside,
with inputs whose correct answers are known in advance. This package provides those inputs and checks.

## Install

```bash
npm install -g onchain-qa     # CLI
npm install onchain-qa        # library
```

## CLI

| Command | Purpose | Exit code |
|---|---|---|
| `address gen [--seed N] [--format table\|csv\|json]` | Eight edge-case TRON inputs, each with the behaviour a correct tool should show | 0 |
| `address validate <ADDRESS>... [--json]` | Validates addresses and says *why* one is invalid | 1 if any is invalid |
| `ledger check - [--json] < FILE.csv` | Reads the CSV from stdin (`-`); this package opens no files. Reconstructs an exported ledger's running balance. Reads English and Traditional Chinese headers | 1 if inconsistent |
| `cases [--format table\|csv\|json]` | The KYT test oracle: 13 cases with expected behaviour | 0 |

Exit code 2 means a usage or input error, so the commands can gate a CI job directly.

### Generate edge-case inputs

```console
$ onchain-qa address gen --seed 7
GEN-01  fresh_valid        valid    "TGueHzDz3HaJcUGkPFntDTKfpQom1MB4wX"
        expected: Report 'no data / unknown'. Must NOT look the same as a clean, known address.
GEN-02  bad_checksum       INVALID  "TGueHzDz3HaJcUGkPFntDTKfpQom1MB4w2"
        expected: Reject as an invalid address. Must not return a risk score.
GEN-03  wrong_prefix       INVALID  "TgFFH6XGkU3BRuQqQg8ChabTSv4hm9X1op"
        expected: Reject: valid base58check, but not a TRON mainnet address.
…
GEN-07  evm_format         INVALID  "0x4c1c5448567396fc279eb52216d038bc7d069032"
        expected: Reject on a TRON query, or ask for the chain. Must not score it as a TRON address.
```

Without `--seed`, every run uses fresh randomness, so the "fresh" address has never been seen on chain.
Use `--seed` for reproducible test runs.

### Validate addresses

```console
$ onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
INVALID  "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"  bad_checksum: the checksum does not match: likely a typo
```

Possible reasons: `empty`, `whitespace`, `not_base58`, `bad_length`, `wrong_prefix`, `bad_checksum`.

### Check a ledger export

Row-by-row balance checks on exports produce false alarms: several rows share one transaction hash, and
transactions in the same second come out in arbitrary order. `ledger check` looks for an order of the
transactions that chains from the opening balance, and reports a problem only when none exists.

```console
$ onchain-qa ledger check - < export.csv
rows: 5   transactions: 4
transactions with several rows (shared hash): 1
timestamps shared by several transactions:    0
naive row-by-row balance mismatches:           3
  line 5 (2026-01-01 10:05:00): expected 130, file says 180
  …

RESULT: INCONSISTENT. Placed 1 of 4 transactions from opening balance 0; stuck at balance 100.
Likely causes: a missing transfer, a wrong amount, or a token filter on the export.
```

### KYT test oracle

```console
$ onchain-qa cases
KYT-01  [coverage]  An address with a public scam report
        expected: Flagged with a fraud/scam category, or elevated risk with that reason shown
KYT-02  [propagation]  An address one hop downstream of KYT-01
        expected: Risk shows exposure to KYT-01 and names it as the source
…
```

## Library

```js
import { validateAddress, generateInputs, checkLedgerCsv, kytCases } from "onchain-qa";
import { readFileSync } from "node:fs";

validateAddress("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u");
// { input: "TR7N…", valid: false, reason: "bad_checksum",
//   message: "the checksum does not match: likely a typo" }

const inputs = generateInputs({ seed: 7 }); // GenCase[]: id, kind, input, valid_tron_address, expected

const report = checkLedgerCsv(readFileSync("export.csv", "utf8"));
if (!report.consistent) console.log(`stuck at ${report.reached} after ${report.placed} transactions`);

kytCases().length; // 13
```

| Export | Returns |
|---|---|
| `validateAddress(address)` | `Validation`: `valid`, and `reason` and `message` when invalid |
| `generateInputs({ seed? })` | `GenCase[]`: eight edge-case inputs with expected behaviour |
| `checkLedgerCsv(csv)` | `LedgerReport`: `consistent`, `placed`, `reached`, `naive_mismatches`, … |
| `kytCases()` | `KytCase[]`: `id`, `area`, `input`, `how_to_obtain`, `expected`, `why` |
| `runCli(args, { inputProvider?, random? })` | `{ stdout, stderr, exit }`: the CLI without a process (`readFile` remains a compatibility alias) |
| `version()` | Version of the bundled core |
| `OnchainQaError` | Thrown on bad input; carries a `code` such as `no_rows` |

All functions are synchronous. The WebAssembly module is loaded on the first call.

## What is in the package

| File | Contents |
|---|---|
| `index.js`, `index.d.ts` | The JavaScript wrapper and its types |
| `bin/onchain-qa.js` | The CLI entry point |
| `wasm-data.js` | The Rust core, built from [`crates/`](https://github.com/Jest-Test-Team/onchain-qa/tree/main/crates), embedded as base64 |

The WebAssembly module imports nothing from the host, so it has no file system, network or clock access.
The package never imports `node:fs`: the module is embedded and the CLI takes input on stdin. CI rebuilds the
`.wasm` from source on every push and fails if the committed bytes (or the embedded copy) differ, so the
published module is the one the source produces.

## Links

- [Source, Rust crate and Go module](https://github.com/Jest-Test-Team/onchain-qa)
- [The study behind it](https://github.com/estateangela/onchain-analytics-qa-kit): method and anonymised
  findings from testing KYT tools on a public scam report
- [Issues](https://github.com/Jest-Test-Team/onchain-qa/issues)

## License

[Apache-2.0](LICENSE)

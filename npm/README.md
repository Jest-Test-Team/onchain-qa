# onchain-qa

QA toolkit for blockchain tracing and KYT tools, for Node.js 20+. The Rust core compiled to
WebAssembly; no dependencies.

```bash
npm install -g onchain-qa
onchain-qa address gen --seed 7          # edge-case TRON inputs and what a correct tool should do
onchain-qa address validate <ADDRESS>    # says why an address is invalid
onchain-qa ledger check export.csv       # running-balance reconstruction of a ledger export
onchain-qa cases                         # KYT test oracle
```

```js
import { validateAddress, generateInputs, checkLedgerCsv, kytCases, runCli } from "onchain-qa";

validateAddress("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u");
// { input: "TR7N…", valid: false, reason: "bad_checksum", message: "the checksum does not match: likely a typo" }
```

Same results as the Rust crate and the Go module. See
[the repository](https://github.com/Jest-Test-Team/onchain-qa).

License: Apache-2.0

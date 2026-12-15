# onchain-qa

Command-line toolkit for QA of blockchain tracing and KYT tools.

```bash
cargo install onchain-qa
onchain-qa address gen --seed 7          # edge-case TRON inputs and what a correct tool should do
onchain-qa address validate <ADDRESS>    # says why an address is invalid (--chain tron|evm|btc|sol)
onchain-qa address detect <ADDRESS>      # which chain an address belongs to
onchain-qa ledger check export.csv       # running-balance reconstruction of a ledger export
onchain-qa cases                         # KYT test oracle
```

The same CLI ships on npm (`npm i -g onchain-qa`) and as a Go module, with identical output.
See [the repository](https://github.com/Jest-Test-Team/onchain-qa).

License: Apache-2.0

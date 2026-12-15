#!/usr/bin/env bash
# Fails unless every package and the committed WASM module carry version X.Y.Z.
# usage: scripts/check-version.sh X.Y.Z
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/check-version.sh X.Y.Z}"
fail=0
check() { # <what> <found>
  if [[ "$2" == "$v" ]]; then echo "ok   $1 $2"; else echo "FAIL $1 is $2, expected $v"; fail=1; fi
}
check "Cargo workspace" "$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)"
check "core requirement" "$(sed -n 's/^onchain-qa-core = .*version = "\([^"]*\)".*/\1/p' Cargo.toml)"
check "npm/package.json" "$(node -p 'require("./npm/package.json").version')"
check "npm wasm module" "$(node --input-type=module -e 'import { version } from "./npm/index.js"; console.log(version())')"
cmp -s npm/onchain_qa.wasm go/onchain_qa.wasm && echo "ok   go wasm module is identical to npm's" \
  || { echo "FAIL go/onchain_qa.wasm differs from npm/onchain_qa.wasm"; fail=1; }
exit $fail

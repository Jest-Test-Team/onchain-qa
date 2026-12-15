#!/usr/bin/env bash
# Build the WebAssembly module and copy it into the npm and Go packages.
#
# Paths are remapped so the bytes do not depend on where the repository or the Cargo home live:
# CI rebuilds the module and fails if the committed files differ (see .github/workflows/ci.yml).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="--remap-path-prefix=$PWD=/src --remap-path-prefix=$cargo_home=/cargo"
export CARGO_TARGET_DIR=target/wasm-build
cargo build --locked -q -p onchain-qa-wasm --profile wasm --target wasm32-unknown-unknown
src="$CARGO_TARGET_DIR/wasm32-unknown-unknown/wasm/onchain_qa_wasm.wasm"
for dest in npm/onchain_qa.wasm go/onchain_qa.wasm; do
  cp "$src" "$dest"
done
node scripts/embed-wasm.mjs
echo "onchain_qa.wasm $(wc -c <"$src" | tr -d ' ') bytes, sha256 $(shasum -a 256 "$src" | cut -c1-16)"

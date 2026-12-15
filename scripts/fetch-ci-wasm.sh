#!/usr/bin/env bash
# Downloads the reference WASM module built by CI (Linux) for the current commit and copies it
# into npm/ and go/. Builds on macOS differ by a few hundred bytes, so commit this one instead.
#
# usage: scripts/fetch-ci-wasm.sh [run-id]     (default: the latest ci run for HEAD)
# Push the source change first and let the ci workflow's wasm-drift job run.
set -euo pipefail
cd "$(dirname "$0")/.."
sha=$(git rev-parse HEAD)
run="${1:-$(gh run list --workflow ci.yml --commit "$sha" --limit 1 --json databaseId -q '.[0].databaseId')}"
[[ -n "$run" ]] || { echo "no ci run for $sha yet: push and wait for the wasm-drift job" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
gh run download "$run" --name onchain_qa-wasm --dir "$tmp"
for dest in npm/onchain_qa.wasm go/onchain_qa.wasm; do
  cp "$tmp/onchain_qa.wasm" "$dest"
done
node scripts/embed-wasm.mjs
echo "onchain_qa.wasm from ci run $run: $(wc -c <npm/onchain_qa.wasm | tr -d ' ') bytes, sha256 $(shasum -a 256 npm/onchain_qa.wasm | cut -c1-16)"

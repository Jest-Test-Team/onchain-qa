#!/usr/bin/env bash
# Builds the Rust, npm and Go CLIs and checks that they print the same stdout, stderr and exit
# code for a set of commands. Run from anywhere; needs cargo, node and go.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
cargo build -q --release --locked -p onchain-qa
(cd go && go build -o "$root/target/onchain-qa-go" ./cmd/onchain-qa)

rust="$root/target/release/onchain-qa"
node_cli="$root/npm/bin/onchain-qa.js"
go_cli="$root/target/onchain-qa-go"

commands=(
  "--help"
  "--version"
  "address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"
  "address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u T0abc"
  "address validate --json TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"
  "address gen --seed 7"
  "address gen --seed 7 --format csv"
  "address gen --seed 7 --format json"
  "ledger check ledger_sample.csv"
  "ledger check ledger_broken.csv --json"
  "cases"
  "cases --format csv"
  "cases --format xml"
  "frobnicate"
)

capture() { # <out-prefix> <cmd...>
  local prefix=$1; shift
  set +e
  "$@" >"$prefix.out" 2>"$prefix.err"
  echo $? >"$prefix.code"
  set -e
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
cd testdata
for cmd in "${commands[@]}"; do
  read -r -a args <<<"$cmd"
  capture "$tmp/rust" "$rust" "${args[@]}"
  if [[ "${args[*]}" == "ledger check "* ]]; then
    # The npm CLI opens no files: same command, file on stdin.
    nargs=("${args[@]}"); nargs[2]=-
    capture "$tmp/node" node "$node_cli" "${nargs[@]}" <"${args[2]}"
  else
    capture "$tmp/node" node "$node_cli" "${args[@]}"
  fi
  capture "$tmp/go" "$go_cli" "${args[@]}"
  same=1
  for impl in node go; do
    for part in out err code; do
      cmp -s "$tmp/rust.$part" "$tmp/$impl.$part" || { same=0; echo "::error::$impl differs from rust on '$cmd' ($part)"; diff "$tmp/rust.$part" "$tmp/$impl.$part" | head -10 || true; }
    done
  done
  [[ $same == 1 ]] && echo "same (exit $(cat "$tmp/rust.code"))  $cmd" || fail=1
done
exit $fail

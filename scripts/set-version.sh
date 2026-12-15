#!/usr/bin/env bash
# Sets the release version everywhere and rebuilds the WASM module, which embeds it.
# usage: scripts/set-version.sh X.Y.Z
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/set-version.sh X.Y.Z}"
[[ "$v" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || { echo "not X.Y.Z: $v" >&2; exit 1; }

# Root Cargo.toml: the workspace version and the core's version requirement.
perl -0pi -e "s/(\[workspace\.package\]\nversion = )\"[^\"]+\"/\${1}\"$v\"/" Cargo.toml
perl -pi -e "s/(onchain-qa-core = \{ path = \"crates\/onchain-qa-core\", version = )\"[^\"]+\"/\${1}\"$v\"/" Cargo.toml
node -e '
  const fs = require("fs");
  const p = JSON.parse(fs.readFileSync("npm/package.json", "utf8"));
  p.version = process.argv[1];
  fs.writeFileSync("npm/package.json", JSON.stringify(p, null, 2) + "\n");
' "$v"
cargo update -q --workspace
scripts/build-wasm.sh
scripts/check-version.sh "$v"

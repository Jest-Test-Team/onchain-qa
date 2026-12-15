// Runs the shared golden vectors (testdata/vectors.json) through the WebAssembly module.
// The Rust and Go suites run the same file, so all three packages must give identical results.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";

import { call, checkLedgerCsv, detectChain, generateInputs, kytCases, runCli, validateAddress, version } from "../index.js";

const testdata = new URL("../../testdata/", import.meta.url);
const vectors = JSON.parse(readFileSync(new URL("vectors.json", testdata), "utf8"));
const read = (name) => readFileSync(new URL(name, testdata), "utf8");
const pkg = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));

test("module version matches package.json", () => {
  assert.equal(version(), pkg.version);
});

test("address.validate vectors", () => {
  for (const v of vectors.validate) assert.deepEqual(validateAddress(v.input, { chain: v.chain }), v.expected, `${v.chain} ${v.input}`);
});

test("address.detect vectors", () => {
  for (const v of vectors.detect) assert.deepEqual(detectChain(v.input), v.expected, v.input);
});

test("validateAddress defaults to TRON", () => {
  assert.equal(validateAddress("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t").valid, true);
  assert.throws(() => validateAddress("x", { chain: "doge" }), { code: "invalid_input" });
});

test("address.generate vectors", () => {
  for (const v of vectors.generate) assert.deepEqual(generateInputs({ seed: v.seed }), v.expected, `seed ${v.seed}`);
});

test("ledger.check_csv vectors", () => {
  for (const v of vectors.ledger) assert.deepEqual(call("ledger.check_csv", { csv: read(v.file) }), v.expected.ok, v.file);
});

test("cli.run vectors", () => {
  for (const v of vectors.cli) {
    const res = runCli(v.args, { inputProvider: read });
    assert.deepEqual({ stdout: res.stdout, stderr: res.stderr, exit: res.exit }, { stdout: v.stdout, stderr: v.stderr, exit: v.exit }, v.args.join(" "));
  }
});

test("unseeded generation uses fresh randomness", () => {
  const a = generateInputs();
  const b = generateInputs();
  assert.notEqual(a[0].input, b[0].input);
  assert.equal(a.filter((c) => c.valid_tron_address).length, 1);
});

test("errors carry a code", () => {
  assert.throws(() => checkLedgerCsv("a\n"), { code: "no_rows" });
  assert.throws(() => call("nope"), { code: "unknown_op" });
  assert.equal(kytCases().length, 13);
});

test("runCli accepts the legacy readFile input-provider alias", () => {
  const res = runCli(["ledger", "check", "ledger_sample.csv"], { readFile: read });
  assert.equal(res.exit, 0);
});

test("bin: exit codes and stdin input", () => {
  const bin = new URL("../bin/onchain-qa.js", import.meta.url).pathname;
  const run = (args, input) => {
    try {
      return { out: execFileSync(process.execPath, [bin, ...args], { encoding: "utf8", input }), code: 0 };
    } catch (e) {
      return { out: e.stdout, code: e.status };
    }
  };
  assert.equal(run(["ledger", "check", "-"], read("ledger_sample.csv")).code, 0);
  assert.equal(run(["ledger", "check", "-"], read("ledger_broken.csv")).code, 1);
  assert.equal(run(["ledger", "check", "missing.csv"]).code, 2); // no file access: must use "-"
  assert.equal(run(["--version"]).out, `onchain-qa ${pkg.version}\n`);
});

test("the package itself never imports node:fs", () => {
  for (const f of ["index.js", "bin/onchain-qa.js", "wasm-data.js"]) {
    assert.doesNotMatch(readFileSync(new URL(`../${f}`, import.meta.url), "utf8"), /node:fs|require\(["']fs/, f);
  }
});

test("embedded wasm is the committed onchain_qa.wasm", async () => {
  const { default: b64 } = await import("../wasm-data.js");
  assert.ok(Buffer.from(b64, "base64").equals(readFileSync(new URL("../onchain_qa.wasm", import.meta.url))));
});

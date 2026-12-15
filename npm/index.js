// onchain-qa for Node.js: the Rust core compiled to WebAssembly. No runtime dependencies.
// The module is embedded (wasm-data.js), so this package never touches the filesystem.
import { getRandomValues } from "node:crypto";
import wasmBase64 from "./wasm-data.js";

const ABI_MAJOR = "1";

export class OnchainQaError extends Error {
  constructor(code, message) {
    super(`${code}: ${message}`);
    this.name = "OnchainQaError";
    this.code = code;
  }
}

const enc = new TextEncoder();
const dec = new TextDecoder();

let cached;

function module() {
  if (cached) return cached;
  const bytes = Buffer.from(wasmBase64, "base64");
  const x = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;

  const write = (data) => {
    const ptr = x.oqa_alloc(data.length);
    new Uint8Array(x.memory.buffer, ptr, data.length).set(data);
    return ptr;
  };

  const call = (op, input = null) => {
    const opBytes = enc.encode(op);
    const inBytes = enc.encode(JSON.stringify(input));
    const opPtr = write(opBytes);
    const inPtr = write(inBytes);
    let packed;
    try {
      packed = x.oqa_call(opPtr, opBytes.length, inPtr, inBytes.length);
    } finally {
      x.oqa_free(opPtr, opBytes.length);
      x.oqa_free(inPtr, inBytes.length);
    }
    const ptr = Number(packed >> 32n);
    const len = Number(packed & 0xffffffffn);
    const text = dec.decode(new Uint8Array(x.memory.buffer, ptr, len).slice());
    x.oqa_free(ptr, len);
    const env = JSON.parse(text);
    if (env.err) throw new OnchainQaError(env.err.code, env.err.message);
    return env.ok;
  };

  const v = call("abi.version");
  if (!v.abi.startsWith(`${ABI_MAJOR}.`)) throw new Error(`unsupported ABI ${v.abi}`);
  cached = { call, version: v.module };
  return cached;
}

/** 40 hex characters of fresh randomness. */
export function entropy() {
  return Array.from(getRandomValues(new Uint8Array(20)), (b) => b.toString(16).padStart(2, "0")).join("");
}

/** Version of the bundled core. */
export function version() {
  return module().version;
}

/** Calls a raw JSON operation (see the Rust crate `onchain_qa_core::api`). */
export function call(op, input = null) {
  return module().call(op, input);
}

/**
 * Validates an address and says why it is invalid.
 * `chain` is "tron" (the default), "evm", "btc" or "sol".
 */
export function validateAddress(address, { chain } = {}) {
  return call("address.validate", chain === undefined ? { address } : { address, chain });
}

/** Says which chains an address is valid on, or which chain it looks like and why it fails there. */
export function detectChain(address) {
  return call("address.detect", { address });
}

/** Edge-case address inputs, with the behaviour a correct tool should show for each. */
export function generateInputs({ seed } = {}) {
  return call("address.generate", seed === undefined ? { entropy: entropy() } : { seed });
}

/** Reconstructs an exported ledger's running balance from CSV text. */
export function checkLedgerCsv(csv) {
  return call("ledger.check_csv", { csv });
}

/** The KYT test oracle. */
export function kytCases() {
  return call("cases.kyt");
}

/**
 * Runs the CLI. `inputProvider(name)` returns an input's text when a command needs one; the
 * default refuses, because this package does not read files itself (the bin script supplies
 * stdin as "-"). `readFile` is accepted as a backwards-compatible alias.
 * Returns `{ stdout, stderr, exit }`.
 */
export function runCli(args, options = {}) {
  const inputProvider =
    options.inputProvider ??
    options.readFile ??
    ((name) => {
      throw new Error(`no file access here; pipe the file in and pass "-" instead of ${name}`);
    });
  const random = options.random ?? entropy();
  const files = {};
  for (;;) {
    const res = call("cli.run", { args, files, entropy: random });
    if (!res.need_files || res.need_files.length === 0) return res;
    for (const path of res.need_files) {
      try {
        files[path] = inputProvider(path);
      } catch (e) {
        throw new Error(`cannot read ${path}: ${e.message}`);
      }
    }
  }
}

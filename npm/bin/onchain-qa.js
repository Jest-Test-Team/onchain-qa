#!/usr/bin/env node
import { runCli } from "../index.js";

let res;
try {
  res = runCli(process.argv.slice(2));
} catch (e) {
  process.stderr.write(`error: ${e.message}\n`);
  process.exit(2);
}
process.stdout.write(res.stdout);
process.stderr.write(res.stderr);
process.exitCode = res.exit;

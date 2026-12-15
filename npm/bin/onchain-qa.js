#!/usr/bin/env node
import { runCli } from "../index.js";

const args = process.argv.slice(2);

// This package has no filesystem access. A command that needs a file takes it on stdin:
//   onchain-qa ledger check - < export.csv
let stdin;
if (args.includes("-")) {
  const chunks = [];
  for await (const chunk of process.stdin) chunks.push(chunk);
  stdin = Buffer.concat(chunks).toString("utf8");
}
const provideStdin = (requestedInput) => {
  if (requestedInput === "-" && stdin !== undefined) return stdin;
  throw new Error(`this package cannot open files; use: ${process.argv[1].split("/").pop()} ... - < input.csv`);
};

let res;
try {
  res = runCli(args, { inputProvider: provideStdin });
} catch (e) {
  process.stderr.write(`error: ${e.message}\n`);
  process.exit(2);
}
process.stdout.write(res.stdout);
process.stderr.write(res.stderr);
process.exitCode = res.exit;

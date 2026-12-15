export class OnchainQaError extends Error {
  readonly code: string;
}

export type InvalidReason =
  | "empty"
  | "whitespace"
  | "not_base58"
  | "bad_length"
  | "wrong_prefix"
  | "bad_checksum";

export interface Validation {
  input: string;
  valid: boolean;
  reason?: InvalidReason;
  message?: string;
}

export interface GenCase {
  id: string;
  kind: string;
  input: string;
  valid_tron_address: boolean;
  expected: string;
}

export interface LedgerMismatch {
  line: number;
  time: string;
  expected: string;
  actual: string;
}

export interface LedgerReport {
  rows: number;
  transactions: number;
  shared_hash_transactions: number;
  shared_timestamps: number;
  naive_mismatches: LedgerMismatch[];
  consistent: boolean;
  opening: string;
  placed: number;
  reached: string;
}

export interface KytCase {
  id: string;
  area: string;
  input: string;
  how_to_obtain: string;
  expected: string;
  why: string;
}

export interface CliResult {
  stdout: string;
  stderr: string;
  exit: number;
}

export function entropy(): string;
export function version(): string;
export function call<T = unknown>(op: string, input?: unknown): T;
export function validateAddress(address: string): Validation;
export function generateInputs(options?: { seed?: number }): GenCase[];
export function checkLedgerCsv(csv: string): LedgerReport;
export function kytCases(): KytCase[];
export function runCli(
  args: string[],
  options?: { readFile?: (path: string) => string; random?: string },
): CliResult;

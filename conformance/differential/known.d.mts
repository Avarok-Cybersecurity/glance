// Types for known.mjs, so the vitest suite under js/test can import it under strict TypeScript.
export interface KnownEntry {
  case: string;
  mode: string;
  rule: string;
  node: unknown;
  reason: string;
}
export interface Run {
  case: string;
  mode: string;
  keys: string[] | null;
}
export function keyOf(rule: string, node: unknown): string;
export function differences(reference: unknown, glance: unknown): string[] | null;
export function judge(runs: Run[], known: KnownEntry[]): string[];
export function validate(known: KnownEntry[]): KnownEntry[];

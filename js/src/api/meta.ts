// rules.json, the single source of rule metadata and messages, as the API layer reads it.
import rulesJson from '../../../rules.json';
import type { CheckEntry, RuleEntry, RulesFile } from '../generated/rules.js';

export const RULES_FILE = rulesJson as unknown as RulesFile;

/** Rules glance implements, in registry order. Unimplemented rules are absent everywhere. */
export const BUILTIN_RULES: readonly RuleEntry[] = RULES_FILE.rules.filter((r) => r.implemented);

export function checkEntry(id: string): CheckEntry {
  const c = RULES_FILE.checks[id];
  if (c === undefined) throw new Error(`glance: rules.json has no check ${id}`);
  return c;
}

/** Version of the interface glance matches (api-reporters.md, version). */
export const AXE_VERSION = '4.14.1';
declare const __GLANCE_VERSION__: string;
/** glance's own version, reported in testEngine. */
export const GLANCE_VERSION: string = typeof __GLANCE_VERSION__ === 'string' ? __GLANCE_VERSION__ : 'dev';

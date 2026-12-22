// Generates, from rules.json (and, for the COMPAT agreement column, conformance/differential/
// known.json): the Rust registry metadata, the TS types, the rule table in docs/COMPAT.md
// (between its rules markers), the inline rule counts in README.md and docs/COMPAT.md, and
// conformance/act-map.json, the table from ACT rule id to the glance rules that implement it,
// read by the ACT runner (conformance/act/). Usage: node scripts/gen-rules.mjs [--check]
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { compatRow } from './lib/compat-row.mjs';
import { Outputs, ROOT, banner, between, inlineAll, pascal, readJson, rustStr } from './lib/gen-util.mjs';

const file = readJson('rules.json');
const out = new Outputs('gen-rules.mjs');
const IMPACTS = ['minor', 'moderate', 'serious', 'critical'];
const GROUPS = ['any', 'all', 'none'];
const LAYERS = ['core', 'api'];
const PRELOAD_ASSETS = ['cssom', 'media'];

function validate() {
  const seen = new Set();
  const used = new Set();
  for (const r of file.rules) {
    if (seen.has(r.id)) throw new Error(`rules.json: duplicate rule ${r.id}`);
    seen.add(r.id);
    if (!IMPACTS.includes(r.impact)) throw new Error(`rules.json: ${r.id}: bad impact ${r.impact}`);
    if (typeof r.topWindowOnly !== 'boolean') throw new Error(`rules.json: ${r.id}: topWindowOnly must be a boolean`);
    if (!LAYERS.includes(r.layer)) throw new Error(`rules.json: ${r.id}: bad layer ${r.layer}`);
    if (!Array.isArray(r.preload) || !r.preload.every((a) => PRELOAD_ASSETS.includes(a))) {
      throw new Error(`rules.json: ${r.id}: preload must list assets among ${PRELOAD_ASSETS.join(', ')}`);
    }
    if (r.layer === 'api' && !r.implemented) throw new Error(`rules.json: ${r.id}: an api-layer rule must be implemented`);
    if (r.implemented && r.checks.length === 0) throw new Error(`rules.json: ${r.id}: implemented without checks`);
    if (!r.implemented && r.checks.length > 0) throw new Error(`rules.json: ${r.id}: checks on an unimplemented rule`);
    for (const c of r.checks) {
      if (!GROUPS.includes(c.group)) throw new Error(`rules.json: ${r.id}: bad group ${c.group}`);
      if (!(c.id in file.checks)) throw new Error(`rules.json: ${r.id}: check ${c.id} has no entry in checks`);
      used.add(c.id);
    }
  }
  for (const id of Object.keys(file.checks)) {
    if (!used.has(id)) throw new Error(`rules.json: check ${id} is used by no rule`);
  }
}

function rust() {
  const rules = file.rules.map((r) => {
    const checks = r.checks.map((c) => `CheckRef { id: ${rustStr(c.id)}, group: Group::${pascal(c.group)} }`);
    return `    RuleMeta { id: ${rustStr(r.id)}, impact: Impact::${pascal(r.impact)}, page_level: ${r.pageLevel}, top_window_only: ${r.topWindowOnly}, implemented: ${r.implemented && r.layer === 'core'}, checks: &[${checks.join(', ')}] },`;
  });
  const checks = Object.entries(file.checks).map(
    ([id, c]) => `    CheckMeta { id: ${rustStr(id)}, default_options: ${rustStr(JSON.stringify(c.options))} },`,
  );
  return `${banner('scripts/gen-rules.mjs', 'rules.json', '//!')}
use crate::engine::meta::{CheckMeta, CheckRef, Group, Impact, RuleMeta};

/// Every rule in rules.json, in registry order. \`implemented\` means implemented in the core;
/// rules of the API layer (\`layer: "api"\`) are evaluated in JS and never reach the core.
#[rustfmt::skip]
pub const RULES: [RuleMeta; ${file.rules.length}] = [
${rules.join('\n')}
];

/// Every check used by an implemented rule, with its default options as JSON.
#[rustfmt::skip]
pub const CHECKS: [CheckMeta; ${Object.keys(file.checks).length}] = [
${checks.join('\n')}
];
`;
}

function ts() {
  const union = (xs) => (xs.length === 0 ? 'never' : xs.map((x) => `'${x}'`).join(' | '));
  const implemented = file.rules.filter((r) => r.implemented).map((r) => r.id);
  return `${banner('scripts/gen-rules.mjs', 'rules.json', '//')}
export type Impact = ${union(IMPACTS)};
export type CheckGroup = ${union(GROUPS)};
export type RuleLayer = ${union(LAYERS)};
export type PreloadAsset = ${union(PRELOAD_ASSETS)};
export type RuleId = ${union(file.rules.map((r) => r.id))};
export type ImplementedRuleId = ${union(implemented)};
export type CheckId = ${union(Object.keys(file.checks))};

/** A message: a template, or a map from data.messageKey to templates with a default. */
export type MessageTemplate = string | { readonly [key: string]: string };

export interface CheckMessages {
  readonly pass: MessageTemplate;
  readonly fail: MessageTemplate;
  readonly incomplete?: MessageTemplate;
}

export interface CheckEntry {
  readonly options: unknown;
  readonly messages: CheckMessages;
}

export interface RuleEntry {
  readonly id: RuleId;
  readonly tags: readonly string[];
  readonly impact: Impact;
  readonly enabled: boolean;
  readonly pageLevel: boolean;
  /** Applies only in the window the run started in, never inside frames. */
  readonly topWindowOnly: boolean;
  readonly actIds: readonly string[];
  readonly description: string;
  readonly help: string;
  /** Assets the run preloads before this rule (options-run.md \`preload\`); such rules come last. */
  readonly preload: readonly PreloadAsset[];
  /** Where the rule is evaluated: the wasm core, or the JS API layer (frame-tested). */
  readonly layer: RuleLayer;
  readonly implemented: boolean;
  readonly checks: ReadonlyArray<{ readonly id: CheckId; readonly group: CheckGroup }>;
}

export interface RulesFile {
  readonly failureSummaries: { readonly all: string; readonly any: string };
  readonly incompleteFallback: string;
  readonly errorOccurred: string;
  readonly rules: readonly RuleEntry[];
  readonly checks: { readonly [id: string]: CheckEntry };
}

export const IMPLEMENTED_RULES: readonly ImplementedRuleId[] = [${implemented.map((x) => `'${x}'`).join(', ')}];
`;
}

function compat() {
  const path = resolve(ROOT, 'docs/COMPAT.md');
  const text = readFileSync(path, 'utf8');
  const begin = '<!-- rules:begin (generated by scripts/gen-rules.mjs from rules.json) -->';
  const known = readJson('conformance/differential/known.json').known;
  const real = readJson('conformance/real-pages/known.json').known;
  const rows = file.rules.map((r) => compatRow(r, known, real));
  const table = ['| Rule | Impact | Default | Status | Notes |', '|---|---|---|---|---|', ...rows].join('\n');
  const counted = inlineAll(text, 'rules-count', String(implementedCount()), 'docs/COMPAT.md');
  return between(counted, begin, '<!-- rules:end -->', table, 'docs/COMPAT.md');
}

const implementedCount = () => file.rules.filter((r) => r.implemented).length;

/** README.md's inline rule counts. */
function readme() {
  const text = readFileSync(resolve(ROOT, 'README.md'), 'utf8');
  return inlineAll(text, 'rules-count', String(implementedCount()), 'README.md');
}

function actMap() {
  const map = new Map();
  for (const r of file.rules) for (const act of r.actIds) map.set(act, [...(map.get(act) ?? []), r.id]);
  const rows = [...map].sort(([a], [b]) => a.localeCompare(b)).map(([act, ids]) => `    ${JSON.stringify(act)}: ${JSON.stringify(ids)}`);
  const comment = `${banner('scripts/gen-rules.mjs', 'the actIds of rules.json', '').trim()} ACT rule id -> glance rule ids, implemented or not.`;
  return `{\n  "$comment": ${JSON.stringify(comment)},\n  "rules": {\n${rows.join(',\n')}\n  }\n}\n`;
}

validate();
out.add('crates/glance-a11y/src/generated/rules_meta.rs', rust());
out.add('js/src/generated/rules.ts', ts());
out.add('docs/COMPAT.md', compat());
out.add('README.md', readme());
out.add('conformance/act-map.json', actMap());
out.finish();

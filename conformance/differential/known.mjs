// The known-differences ratchet (conformance/differential/known.json). Pure: run.mjs feeds it
// the results of each case and mode, and it says which differences are new and which listed
// ones no longer occur. A listed difference is allowed. Anything else fails: a new difference,
// one that cannot be pinned to a rule and node, or a listed one that now agrees.
import { diff } from './compare.mjs';

const GROUPS = ['inapplicable', 'passes', 'incomplete', 'violations'];

/** One rule's node, or the rule itself (`node: null`), as an identity string. */
export function keyOf(rule, node) {
  return `${rule} ${node === null ? '*' : JSON.stringify(node)}`;
}

function index(results) {
  const out = new Map();
  for (const group of GROUPS) {
    for (const r of results?.[group] ?? []) {
      const { nodes = [], ...rule } = r;
      out.set(keyOf(r.id, null), { group, value: rule });
      for (const n of nodes) out.set(keyOf(r.id, n.target ?? null), { group, value: n });
    }
  }
  return out;
}

/**
 * The (rule, node) pairs on which two results objects differ, or `null` when they differ in
 * a way no pair explains (the order of rules or nodes, say).
 */
export function differences(reference, glance) {
  if (diff(reference, glance).length === 0) return [];
  const a = index(reference);
  const b = index(glance);
  const out = [];
  for (const k of new Set([...a.keys(), ...b.keys()])) {
    const x = a.get(k);
    const y = b.get(k);
    if (x === undefined || y === undefined || x.group !== y.group || diff(x.value, y.value).length > 0) {
      out.push(k);
    }
  }
  return out.length === 0 ? null : out;
}

function entryKey(e) {
  return `${e.case} [${e.mode}] ${keyOf(e.rule, e.node ?? null)}`;
}

/**
 * Judges what one run found against the known list. `runs` holds one item per case and mode
 * that ran: `{ case, mode, keys }`, where `keys` comes from `differences` (null when
 * unattributed). Entries for cases or modes that did not run are neither used nor stale.
 */
export function judge(runs, known) {
  const listed = new Map(known.map((e) => [entryKey(e), e]));
  const seen = new Set();
  const failures = [];
  const ran = new Set();
  for (const r of runs) {
    ran.add(`${r.case} [${r.mode}]`);
    if (r.keys === null) {
      failures.push(`${r.case} [${r.mode}]: differs, but not on any one rule and node`);
      continue;
    }
    for (const k of r.keys) {
      const id = `${r.case} [${r.mode}] ${k}`;
      if (listed.has(id)) seen.add(id);
      else failures.push(`${id}: new difference`);
    }
  }
  for (const [id, e] of listed) {
    if (!ran.has(`${e.case} [${e.mode}]`) || seen.has(id)) continue;
    failures.push(`${id}: agrees now; remove it from known.json`);
  }
  return failures;
}

/** Throws unless every entry names its case, mode, rule and node and gives a COMPAT reason. */
export function validate(known) {
  for (const e of known) {
    for (const f of ['case', 'mode', 'rule', 'reason']) {
      if (typeof e[f] !== 'string' || e[f] === '') throw new Error(`known.json: entry without ${f}`);
    }
    if (!('node' in e)) throw new Error(`known.json: ${e.case} entry without node`);
    if (!e.reason.includes('docs/COMPAT.md')) throw new Error(`known.json: ${e.case} reason must cite docs/COMPAT.md`);
  }
  return known;
}

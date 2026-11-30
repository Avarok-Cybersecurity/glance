// The fast-mode subset invariant and agreement tally. Pure: run.mjs feeds it the exact and fast
// results objects of each case and mode. Fast mode may miss a finding or report it as
// incomplete; it must never report a violation (rule, node) that exact mode does not.
import { diff } from '../differential/compare.mjs';
import { keyOf } from '../differential/known.mjs';

export const GROUPS = ['inapplicable', 'passes', 'incomplete', 'violations'];

function violationKeys(results) {
  const out = new Set();
  for (const r of results?.violations ?? []) for (const n of r.nodes ?? []) out.add(keyOf(r.id, n.target ?? null));
  return out;
}

/** The (rule, node) keys fast mode reports as violations and exact mode does not. */
export function fastOnlyViolations(exact, fast) {
  const known = violationKeys(exact);
  return [...violationKeys(fast)].filter((k) => !known.has(k)).sort();
}

/** Per rule id: its entry in each group it appears in, nodes included. */
function byRule(results) {
  const out = new Map();
  for (const g of GROUPS) {
    for (const r of results?.[g] ?? []) {
      const entry = out.get(r.id) ?? {};
      entry[g] = r;
      out.set(r.id, entry);
    }
  }
  return out;
}

const targets = (entry, g) => (entry?.[g]?.nodes ?? []).map((n) => JSON.stringify(n.target ?? null)).sort().join('\n');

/**
 * How each rule of one run compares: `identical` when its entries in every group agree field by
 * field (compare.mjs, so the human-readable fields are ignored), `sameNodes` when every group
 * holds the same node targets. Rule ids sorted.
 */
export function ruleAgreement(exact, fast) {
  const a = byRule(exact);
  const b = byRule(fast);
  const ids = [...new Set([...a.keys(), ...b.keys()])].sort();
  return ids.map((id) => {
    const x = a.get(id);
    const y = b.get(id);
    const identical = x !== undefined && y !== undefined && diff(x, y).length === 0;
    const sameNodes = identical || GROUPS.every((g) => (x?.[g] === undefined) === (y?.[g] === undefined) && targets(x, g) === targets(y, g));
    return { id, identical, sameNodes };
  });
}

/** Adds one run's ruleAgreement to `tally` (rule id -> { runs, identical, sameNodes }). */
export function count(tally, agreement) {
  for (const { id, identical, sameNodes } of agreement) {
    const t = tally[id] ?? { runs: 0, identical: 0, sameNodes: 0 };
    t.runs += 1;
    if (identical) t.identical += 1;
    if (sameNodes) t.sameNodes += 1;
    tally[id] = t;
  }
  return tally;
}

/** A tally with its rules in id order, so the committed file does not depend on run order. */
export function sorted(tally) {
  return Object.fromEntries(Object.keys(tally).sort().map((id) => [id, tally[id]]));
}

/** agreement.json's text: one line per rule, so the file stays short and diffs by rule. */
export function formatAgreement(measured) {
  const rules = Object.entries(sorted(measured.rules)).map(([id, t]) => `  ${JSON.stringify(id)}: ${JSON.stringify(t)}`);
  return `{\n "modes": ${JSON.stringify(measured.modes)},\n "runs": ${measured.runs},\n "rules": {\n${rules.join(',\n')}\n }\n}\n`;
}

/** Throws unless every trade names an id, the rules it touches and what it gives up. */
export function validateTrades(trades) {
  if (!Array.isArray(trades)) throw new Error('trades.json: `trades` must be an array');
  const ids = new Set();
  for (const t of trades) {
    if (typeof t.id !== 'string' || t.id === '') throw new Error('trades.json: a trade without an id');
    if (ids.has(t.id)) throw new Error(`trades.json: duplicate trade ${t.id}`);
    ids.add(t.id);
    if (!Array.isArray(t.rules) || t.rules.length === 0 || !t.rules.every((r) => typeof r === 'string')) {
      throw new Error(`trades.json: ${t.id}: \`rules\` must list rule ids`);
    }
    if (typeof t.gives !== 'string' || t.gives === '') throw new Error(`trades.json: ${t.id}: \`gives\` must say what it gives up`);
  }
  return trades;
}

/**
 * Problems with a whole harness run: any fast-only violation, any disagreement on a rule no
 * trade lists (fast mode differs only where it says it does), and a committed tally that no
 * longer matches what was measured.
 */
export function judge({ violations, tally, trades, committed }) {
  const out = violations.map((v) => `${v.case} [${v.mode}] ${v.key}: violation in fast mode only`);
  const traded = new Set(trades.flatMap((t) => t.rules));
  for (const [id, t] of Object.entries(tally)) {
    if (t.identical < t.runs && !traded.has(id)) out.push(`${id}: fast differs from exact on ${t.runs - t.identical} of ${t.runs} runs, but no trade in trades.json lists it`);
  }
  if (committed !== null && JSON.stringify(sorted(tally)) !== JSON.stringify(sorted(committed))) {
    out.push('agreement.json is stale: rerun with --write and regenerate (npm run gen)');
  }
  return out;
}

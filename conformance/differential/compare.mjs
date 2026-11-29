// Field-by-field comparison of two results objects, ignoring the human-readable and
// run-specific fields glance writes in its own words or cannot share (docs/design/04-proof.md).

export const EXCLUDED = new Set([
  'description', 'help', 'message', 'failureSummary', 'timestamp', 'testEngine', 'helpUrl', 'toolOptions',
]);

const GROUPS = ['inapplicable', 'passes', 'incomplete', 'violations'];

/** Keeps only the rules in `ids` in every result group (used for whole-document runs). */
export function restrictToRules(results, ids) {
  const out = { ...results };
  for (const g of GROUPS) if (Array.isArray(out[g])) out[g] = out[g].filter((r) => ids.has(r.id));
  return out;
}

// Stack traces are compared only for presence and never printed: the reference's stack would
// show its internals, which the clean-room rules forbid reading (implementer-brief.md).
const REDACTED = new Set(['stack']);

function strip(v) {
  if (Array.isArray(v)) return v.map(strip);
  if (v === null || typeof v !== 'object') return v;
  const out = {};
  for (const [k, x] of Object.entries(v)) {
    if (EXCLUDED.has(k)) continue;
    out[k] = REDACTED.has(k) ? (typeof x === 'string' ? '<stack>' : '<no stack>') : strip(x);
  }
  return out;
}

const show = (v) => (v === undefined ? 'undefined' : JSON.stringify(v));

function walk(a, b, path, diffs) {
  if (Array.isArray(a) && Array.isArray(b)) {
    if (a.length !== b.length) diffs.push(`${path}: length reference ${a.length}, glance ${b.length}`);
    for (let i = 0; i < Math.min(a.length, b.length); i++) walk(a[i], b[i], `${path}[${i}]`, diffs);
    return;
  }
  if (a && b && typeof a === 'object' && typeof b === 'object' && !Array.isArray(a) && !Array.isArray(b)) {
    const ka = Object.keys(a);
    const kb = Object.keys(b);
    if (ka.join() !== kb.join()) diffs.push(`${path}: keys reference [${ka}] glance [${kb}]`);
    for (const k of ka) if (k in b) walk(a[k], b[k], `${path}.${k}`, diffs);
    return;
  }
  if (show(a) !== show(b)) diffs.push(`${path}: reference ${show(a)}, glance ${show(b)}`);
}

/** Differences as printable lines; empty when the objects agree. */
export function diff(reference, glance) {
  const diffs = [];
  walk(strip(reference), strip(glance), '$', diffs);
  return diffs;
}

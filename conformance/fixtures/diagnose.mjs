// Per-check diagnostics for the fixture nodes where glance's outcome differs from the fixture's
// expectation (docs/spec/integration-fixtures.md § Diagnostics). Pure. The output is built only
// from a whitelist of glance's own fields: the node's group, its check ids, whether each listed
// check passed, failed or could not tell, and a messageKey that is a bare identifier. Nothing
// else from a result is read: no node.html, no failureSummary, no other data value, and never
// anything from the reference's results, which this function is not given.

const ID = /^[a-z0-9-]+$/;
const MESSAGE_KEY = /^[A-Za-z]+$/;
const GROUPS = ['violations', 'passes', 'incomplete', 'inapplicable'];
const STATUS = { violations: 'fail', passes: 'pass', incomplete: 'cantTell' };
const key = (t) => JSON.stringify(t);

function nodesOf(results, group, ruleId) {
  return (results[group] ?? []).filter((r) => r.id === ruleId).flatMap((r) => r.nodes ?? []);
}

function check(c, status) {
  if (typeof c?.id !== 'string' || !ID.test(c.id)) return null;
  const mk = c.data !== null && typeof c.data === 'object' ? c.data.messageKey : undefined;
  const suffix = typeof mk === 'string' && MESSAGE_KEY.test(mk) ? ` key=${mk}` : '';
  return `${c.id}:${status}${suffix}`;
}

function describe(node, group) {
  const status = STATUS[group];
  const kinds = ['any', 'all', 'none'].map((k) => {
    const ids = (Array.isArray(node[k]) ? node[k] : []).map((c) => check(c, status)).filter((x) => x !== null);
    return `${k}=[${ids.join(',')}]`;
  });
  return `${group} ${kinds.join(' ')}`;
}

/**
 * Lines for every target that `expected` ({ group: target[] }) and glance's `results` disagree
 * on: where glance reported that target, its group and per-check outcome; otherwise that glance
 * did not report it.
 */
export function glanceDiagnostics(expected, results, ruleId) {
  const mismatched = new Set();
  for (const [group, want] of Object.entries(expected)) {
    const got = nodesOf(results, group, ruleId).map((n) => key(n.target));
    const wantKeys = want.map(key);
    for (const k of wantKeys) if (!got.includes(k)) mismatched.add(k);
    for (const k of got) if (!wantKeys.includes(k)) mismatched.add(k);
  }
  const lines = [];
  for (const k of [...mismatched].sort()) {
    const found = [];
    for (const group of GROUPS) {
      for (const n of nodesOf(results, group, ruleId)) if (key(n.target) === k) found.push(describe(n, group));
    }
    if (found.length === 0) lines.push(`${k}: not reported (inapplicable)`);
    for (const f of found) lines.push(`${k}: ${f}`);
  }
  return lines;
}

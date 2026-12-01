// One row of the generated rule table in docs/COMPAT.md. Agreement is derived, never stated:
// conformance/differential/known.json is the list of differences CI allows (known.mjs fails any
// unlisted difference and any entry that agrees now), so a rule with no entry there agrees with
// the reference on every differential case, and a rule with entries differs on exactly those.
// conformance/real-pages/known.json lists the node differences left on the recorded pages; a
// rule with entries there differs too. Pure: a rules.json entry and both known lists in, a row out.

/** Distinct cases and node counts of the known differences for one rule. */
export function knownFor(ruleId, known) {
  const mine = known.filter((k) => k.rule === ruleId);
  const cases = [...new Set(mine.map((k) => k.case))].sort();
  return { entries: mine.length, cases };
}

/** Pages and node count of the real-page known differences (conformance/real-pages/known.json)
 * for one rule. */
export function realFor(ruleId, real) {
  const mine = real.filter((k) => k.rule === ruleId);
  return { nodes: mine.reduce((s, k) => s + k.count, 0), pages: [...new Set(mine.map((k) => k.page))].sort() };
}

/** The table row for a rules.json entry, given every known.json entry of the differential and
 * of the real-page comparison. */
export function compatRow(rule, known, real) {
  const act = rule.actIds.length > 0 ? `ACT ${rule.actIds.join(', ')}: departures in COMPAT-ACT.md` : 'no ACT rule';
  const head = `| \`${rule.id}\` | ${rule.impact} | ${rule.enabled ? 'yes' : 'no'} |`;
  if (!rule.implemented) return `${head} planned |  |`;
  const k = knownFor(rule.id, known);
  const r = realFor(rule.id, real);
  const pages = r.nodes === 0 ? '' : `real pages: ${r.nodes} nodes on ${r.pages.join(', ')} (conformance/real-pages/known.json, see COMPAT-REAL-PAGES.md); `;
  if (k.entries === 0) return `${head} **${pages ? 'differs' : 'same'}** | differential suite: every case agrees; ${pages}${act} |`;
  const where = `${k.entries} known difference${k.entries === 1 ? '' : 's'} on ${k.cases.length} case${k.cases.length === 1 ? '' : 's'}`;
  return `${head} **differs** | differential suite: ${where} (conformance/differential/known.json, see Known differences); ${pages}${act} |`;
}

// One row of the generated rule table in docs/COMPAT.md. Agreement is derived, never stated:
// conformance/differential/known.json is the list of differences CI allows (known.mjs fails any
// unlisted difference and any entry that agrees now), so a rule with no entry there agrees with
// the reference on every differential case, and a rule with entries differs on exactly those.
// Pure: a rules.json entry and the known.json entries in, a table row out.

/** Distinct cases and node counts of the known differences for one rule. */
export function knownFor(ruleId, known) {
  const mine = known.filter((k) => k.rule === ruleId);
  const cases = [...new Set(mine.map((k) => k.case))].sort();
  return { entries: mine.length, cases };
}

/** The table row for a rules.json entry, given every known.json entry. */
export function compatRow(rule, known) {
  const act = rule.actIds.length > 0 ? `ACT ${rule.actIds.join(', ')}: departures in COMPAT-ACT.md` : 'no ACT rule';
  const head = `| \`${rule.id}\` | ${rule.impact} | ${rule.enabled ? 'yes' : 'no'} |`;
  if (!rule.implemented) return `${head} planned |  |`;
  const k = knownFor(rule.id, known);
  if (k.entries === 0) return `${head} **same** | differential suite: every case agrees; ${act} |`;
  const where = `${k.entries} known difference${k.entries === 1 ? '' : 's'} on ${k.cases.length} case${k.cases.length === 1 ? '' : 's'}`;
  return `${head} **differs** | differential suite: ${where} (conformance/differential/known.json, see Known differences); ${act} |`;
}

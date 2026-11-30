// ACT outcomes from a results object. An ACT rule maps to one or more glance rules
// (conformance/act-map.json); the case's outcome is the strongest one any of them reports:
// failed, then cantTell (incomplete), then passed, else inapplicable. Pure.

const ORDER = [['violations', 'failed'], ['incomplete', 'cantTell'], ['passes', 'passed']];

/** The ACT outcome of `results` restricted to the rule ids in `ids` (a Set). */
export function actOutcome(results, ids) {
  for (const [group, outcome] of ORDER) {
    if (results[group].some((r) => ids.has(r.id))) return outcome;
  }
  return 'inapplicable';
}

/** True when `outcome` is not exactly the ACT expectation. */
export function departs(expected, outcome) {
  return expected !== outcome;
}

/** ACT consistency: a failed example must not be reported passed or inapplicable, and a passed
 * or inapplicable example must not be reported failed. cantTell is consistent with any. */
export function consistent(expected, outcome) {
  if (outcome === 'cantTell') return true;
  return expected === 'failed' ? outcome === 'failed' : outcome !== 'failed';
}

// Compares the groups a fixture asserts with one rule's results (docs/spec/integration-fixtures.md
// §2, recommended behaviour): strict, order-insensitive, targets matched as whole arrays by
// string equality. An order difference is a note, never a failure. Pure.

const key = (t) => JSON.stringify(t);

function targetsOf(results, group, ruleId) {
  return (results[group] ?? []).filter((r) => r.id === ruleId).flatMap((r) => r.nodes.map((n) => n.target));
}

/** { ok, problems: string[], notes: string[] } for `expected` ({ group: target[] }). */
export function compareGroups(expected, results, ruleId) {
  const problems = [];
  const notes = [];
  for (const [group, want] of Object.entries(expected)) {
    const got = targetsOf(results, group, ruleId);
    const wantKeys = want.map(key);
    const gotKeys = got.map(key);
    const missing = wantKeys.filter((k) => !gotKeys.includes(k));
    const unexpected = gotKeys.filter((k) => !wantKeys.includes(k));
    for (const k of missing) problems.push(`${group}: missing ${k}`);
    for (const k of unexpected) problems.push(`${group}: unexpected ${k}`);
    if (missing.length === 0 && unexpected.length === 0 && wantKeys.join() !== gotKeys.join()) {
      notes.push(`${group}: same targets, different order`);
    }
  }
  return { ok: problems.length === 0, problems, notes };
}

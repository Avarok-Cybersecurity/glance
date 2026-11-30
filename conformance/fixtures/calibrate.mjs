// How a fixture the reference itself fails under this runner is judged, and the guard on the
// calibration (docs/design/04-proof.md 4.3). Pure.
//
// Where the reference disagrees with its own fixture under this runner, and the cause is not
// known (it may be this runner's, gap G1), two outcomes are right: the fixture's, and the
// reference's actual one (as with ACT, 4.1). glance passes when it meets either; otherwise its
// problems are those beyond the reference's, and the reference's it lacks.

/** glance's verdict, judged against the reference's where the reference fails the fixture. */
export function judge(glance, reference) {
  if (reference.ok || glance.ok) return { ...glance, matchesReference: false };
  const theirs = new Set(reference.problems);
  const ours = new Set(glance.problems);
  const extra = glance.problems.filter((p) => !theirs.has(p));
  const lacking = reference.problems.filter((p) => !ours.has(p)).map((p) => `${p} (the reference's, not glance's)`);
  const problems = [...extra, ...lacking];
  return { ok: problems.length === 0, problems, notes: glance.notes, matchesReference: problems.length === 0 };
}

/** Problems with the calibration: the reference failing a fixture `listed` does not name, or
 * passing one it does. `outcomes` is [id, referencePassed][]; full runs only. */
export function calibrationProblems(outcomes, listed) {
  const out = [];
  const ran = new Set(outcomes.map(([id]) => id));
  for (const [id, ok] of outcomes) {
    if (!ok && !listed.has(id)) out.push(`reference fails ${id}, not listed under $reference in known.json`);
    if (ok && listed.has(id)) out.push(`reference now passes ${id}: remove it from $reference in known.json`);
  }
  for (const id of listed) if (!ran.has(id)) out.push(`$reference in known.json names ${id}, which this run did not run`);
  return out;
}

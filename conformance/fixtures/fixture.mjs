// Reads one integration-fixture JSON (docs/spec/integration-fixtures.md §2) into the groups it
// asserts. Pure: the caller reads the file and never prints it. Every group key is optional
// (absent = not asserted); keys this runner does not know are returned, by name only, for the
// log.

export const GROUPS = ['violations', 'passes', 'incomplete'];
const KNOWN = new Set(['description', 'rule', ...GROUPS]);

const isTarget = (t) => Array.isArray(t) && t.length > 0 && t.every((s) => typeof s === 'string');

/** { rule, groups: { [group]: string[][] }, unknownKeys } */
export function readFixture(text, name) {
  const f = JSON.parse(text);
  if (typeof f.rule !== 'string' || f.rule === '') throw new Error(`${name}: no rule id`);
  const groups = {};
  for (const g of GROUPS) {
    if (!(g in f)) continue;
    if (!Array.isArray(f[g])) throw new Error(`${name}: ${g} is not an array`);
    f[g].forEach((t, i) => {
      if (!isTarget(t)) throw new Error(`${name}: ${g}[${i}] is not a target`);
    });
    groups[g] = f[g].map((t) => t.map((s) => s.trim()));
  }
  return { rule: f.rule, groups, unknownKeys: Object.keys(f).filter((k) => !KNOWN.has(k)) };
}

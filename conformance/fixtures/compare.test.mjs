import { describe, expect, it } from 'vitest';
import { compareGroups } from './compare.mjs';

const results = (groups) => Object.fromEntries(['violations', 'passes', 'incomplete', 'inapplicable'].map((g) => [g,
  (groups[g] ?? []).map(([id, targets]) => ({ id, nodes: targets.map((target) => ({ target })) }))]));

describe('compareGroups', () => {
  it('passes when every asserted group holds exactly the listed targets, in any order', () => {
    const r = results({ violations: [['x', [['#b'], ['#a']]]], passes: [['x', [['#c']]]] });
    const c = compareGroups({ violations: [['#a'], ['#b']], passes: [['#c']] }, r, 'x');
    expect(c).toEqual({ ok: true, problems: [], notes: ['violations: same targets, different order'] });
  });
  it('reports a missing and an unexpected target per group', () => {
    const r = results({ passes: [['x', [['#a'], ['#z']]]] });
    const c = compareGroups({ passes: [['#a'], ['#b']] }, r, 'x');
    expect(c.ok).toBe(false);
    expect(c.problems).toEqual(['passes: missing ["#b"]', 'passes: unexpected ["#z"]']);
  });
  it('reads only the rule under test and leaves unasserted groups alone', () => {
    const r = results({ violations: [['other', [['#a']]]], incomplete: [['x', [['#q']]]] });
    expect(compareGroups({ violations: [] }, r, 'x').ok).toBe(true);
  });
  it('matches frame paths as whole arrays', () => {
    const r = results({ passes: [['x', [['#f', '#a']]]] });
    expect(compareGroups({ passes: [['#a']] }, r, 'x').problems).toEqual(['passes: missing ["#a"]', 'passes: unexpected ["#f","#a"]']);
  });
});

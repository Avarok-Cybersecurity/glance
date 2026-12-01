// Each configuration's axe.run options, and which engines it measures: `common-fast` is glance's
// fast mode over the common rules, and axe-core, which has no fast mode, is not run for it.
import { describe, expect, it } from 'vitest';
import { CONFIGS, ENGINES, enginesFor, runOptions, tally } from './measure.mjs';

const lists = { tags: ['wcag2a'], common: ['a', 'b'], all: ['a', 'b', 'c'] };

describe('bench configurations', () => {
  it('gives each configuration its options', () => {
    expect(runOptions('citadel-tags', lists)).toEqual({ runOnly: { type: 'tag', values: ['wcag2a'] } });
    expect(runOptions('default', lists)).toEqual({});
    expect(runOptions('full', lists)).toEqual({ runOnly: { type: 'rule', values: ['a', 'b', 'c'] } });
    expect(runOptions('common', lists)).toEqual({ runOnly: { type: 'rule', values: ['a', 'b'] } });
  });
  it('runs common-fast as common with fast mode on', () => {
    expect(runOptions('common-fast', lists)).toEqual({ runOnly: { type: 'rule', values: ['a', 'b'] }, fast: true });
    expect(CONFIGS).toContain('common-fast');
  });
  it('measures common-fast under glance only, every other configuration under both engines', () => {
    expect(enginesFor('common-fast')).toEqual(['glance']);
    for (const c of CONFIGS.filter((x) => x !== 'common-fast')) expect(enginesFor(c)).toEqual(ENGINES);
  });
  it('refuses a configuration it does not know', () => {
    expect(() => runOptions('fast', lists)).toThrow(/unknown configuration/);
    expect(() => enginesFor('fast')).toThrow(/unknown configuration/);
  });
});

describe('result tallies', () => {
  const rule = (id, n) => ({ id, nodes: Array.from({ length: n }, () => ({})) });
  it('counts a rule once however many groups its nodes landed in', () => {
    const groups = {
      violations: [rule('a', 2)], passes: [rule('a', 3), rule('b', 1)], incomplete: [rule('a', 1)], inapplicable: [rule('c', 0)],
    };
    expect(tally(groups)).toEqual({ rules: 3, nodes: { violations: 2, passes: 4, incomplete: 1 } });
  });
  it('counts no rules for empty results', () => {
    expect(tally({ violations: [], passes: [], incomplete: [], inapplicable: [] })).toEqual({ rules: 0, nodes: { violations: 0, passes: 0, incomplete: 0 } });
  });
});

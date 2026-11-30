import { describe, expect, it } from 'vitest';
import { differences, judge, keyOf, validate, type KnownEntry } from '../../conformance/differential/known.mjs';

const node = (target: string[], key: string): Record<string, unknown> => ({
  target,
  any: [{ id: 'color-contrast', data: { messageKey: key } }],
});
const results = (nodes: Record<string, unknown>[]): Record<string, unknown> => ({
  incomplete: [{ id: 'color-contrast', nodes }],
});
const entry = (target: string[]): KnownEntry => ({
  case: 'facts/visibility',
  mode: 'default',
  rule: 'color-contrast',
  node: target,
  reason: 'docs/COMPAT.md, Known differences: color-contrast',
});

describe('differences', () => {
  it('is empty when the results agree', () => {
    expect(differences(results([node(['#a'], 'x')]), results([node(['#a'], 'x')]))).toEqual([]);
  });

  it('names the rule and node that differ', () => {
    const a = results([node(['#a'], 'x'), node(['#b'], 'x')]);
    const b = results([node(['#a'], 'x'), node(['#b'], 'y')]);
    expect(differences(a, b)).toEqual([keyOf('color-contrast', ['#b'])]);
  });

  it('is null for an order-only difference no rule and node explains', () => {
    const a = results([node(['#a'], 'x'), node(['#b'], 'x')]);
    const b = results([node(['#b'], 'x'), node(['#a'], 'x')]);
    expect(differences(a, b)).toBeNull();
  });
});

describe('judge', () => {
  const run = (keys: string[] | null) => [{ case: 'facts/visibility', mode: 'default', keys }];
  const known = [entry(['#b'])];

  it('allows a listed difference', () => {
    expect(judge(run([keyOf('color-contrast', ['#b'])]), known)).toEqual([]);
  });

  it('fails an unlisted difference (negative control)', () => {
    const out = judge(run([keyOf('color-contrast', ['#b']), keyOf('color-contrast', ['#c'])]), known);
    expect(out).toHaveLength(1);
    expect(out[0]).toContain('new difference');
  });

  it('fails a stale entry that agrees now (negative control)', () => {
    const out = judge(run([]), known);
    expect(out).toHaveLength(1);
    expect(out[0]).toContain('remove it from known.json');
  });

  it('fails an unattributed difference even when its case is listed', () => {
    expect(judge(run(null), known)[0]).toContain('not on any one rule and node');
  });

  it('ignores entries for a case or mode that did not run', () => {
    expect(judge([{ case: 'facts/visibility', mode: 'rule', keys: [] }], known)).toEqual([]);
  });
});

describe('validate', () => {
  it('rejects an entry whose reason does not cite COMPAT.md', () => {
    expect(() => validate([{ ...entry(['#b']), reason: 'flaky' }])).toThrow('docs/COMPAT.md');
  });
});

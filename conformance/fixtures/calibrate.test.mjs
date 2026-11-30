import { describe, expect, it } from 'vitest';
import { calibrationProblems, judge } from './calibrate.mjs';

const v = (problems) => ({ ok: problems.length === 0, problems, notes: [] });

describe('judge', () => {
  it('keeps glance\'s own verdict where the reference passes the fixture', () => {
    expect(judge(v(['passes: missing ["#a"]']), v([]))).toEqual({ ...v(['passes: missing ["#a"]']), matchesReference: false });
  });
  it('passes glance when it meets the fixture although the reference does not', () => {
    expect(judge(v([]), v(['passes: missing ["#a"]']))).toEqual({ ...v([]), matchesReference: false });
  });
  it('passes glance when it mismatches the fixture exactly as the reference does', () => {
    const r = v(['violations: unexpected ["#a"]', 'passes: missing ["#a"]']);
    expect(judge(v(['passes: missing ["#a"]', 'violations: unexpected ["#a"]']), r)).toEqual({ ok: true, problems: [], notes: [], matchesReference: true });
  });
  it('fails glance on a mismatch beyond the reference\'s, and on one of the reference\'s it lacks', () => {
    const r = v(['passes: missing ["#a"]', 'passes: missing ["#b"]']);
    const j = judge(v(['passes: missing ["#a"]', 'passes: missing ["#c"]']), r);
    expect(j.ok).toBe(false);
    expect(j.problems).toEqual(['passes: missing ["#c"]', 'passes: missing ["#b"] (the reference\'s, not glance\'s)']);
  });
});

describe('calibrationProblems', () => {
  it('is empty when the listed fixtures are exactly the ones the reference fails', () => {
    expect(calibrationProblems([['a/a', true], ['b/b', false]], new Set(['b/b']))).toEqual([]);
  });
  it('reports a new reference failure, a stale entry, and an entry that did not run', () => {
    expect(calibrationProblems([['a/a', false], ['b/b', true]], new Set(['b/b', 'c/c']))).toEqual([
      'reference fails a/a, not listed under $reference in known.json',
      'reference now passes b/b: remove it from $reference in known.json',
      '$reference in known.json names c/c, which this run did not run',
    ]);
  });
});

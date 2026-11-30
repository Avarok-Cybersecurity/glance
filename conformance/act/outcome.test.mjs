import { describe, expect, it } from 'vitest';
import { actOutcome, consistent, departs } from './outcome.mjs';

const results = (groups) => ({
  violations: (groups.violations ?? []).map((id) => ({ id })),
  incomplete: (groups.incomplete ?? []).map((id) => ({ id })),
  passes: (groups.passes ?? []).map((id) => ({ id })),
  inapplicable: (groups.inapplicable ?? []).map((id) => ({ id })),
});

describe('actOutcome', () => {
  const ids = new Set(['a', 'b']);
  it('is failed when any mapped rule has a violation, whatever the others say', () => {
    expect(actOutcome(results({ violations: ['b'], passes: ['a'] }), ids)).toBe('failed');
  });
  it('is cantTell when nothing fails and a mapped rule is incomplete', () => {
    expect(actOutcome(results({ incomplete: ['a'], passes: ['b'] }), ids)).toBe('cantTell');
  });
  it('is passed when a mapped rule passes and none fails or is incomplete', () => {
    expect(actOutcome(results({ passes: ['a'], inapplicable: ['b'] }), ids)).toBe('passed');
  });
  it('is inapplicable when every mapped rule is inapplicable', () => {
    expect(actOutcome(results({ inapplicable: ['a', 'b'] }), ids)).toBe('inapplicable');
  });
  it('ignores rules outside the mapping', () => {
    expect(actOutcome(results({ violations: ['z'], inapplicable: ['a'] }), ids)).toBe('inapplicable');
  });
});

describe('departs', () => {
  it('is false only when the outcome equals the expectation', () => {
    expect(departs('failed', 'failed')).toBe(false);
    expect(departs('passed', 'inapplicable')).toBe(true);
    expect(departs('failed', 'cantTell')).toBe(true);
  });
});

describe('consistent', () => {
  it('rejects a missed failure and a false failure, accepts cantTell and passed-for-inapplicable', () => {
    expect(consistent('failed', 'passed')).toBe(false);
    expect(consistent('failed', 'inapplicable')).toBe(false);
    expect(consistent('passed', 'failed')).toBe(false);
    expect(consistent('failed', 'cantTell')).toBe(true);
    expect(consistent('inapplicable', 'passed')).toBe(true);
  });
});

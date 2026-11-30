import { describe, expect, it } from 'vitest';
import { count, fastOnlyViolations, formatAgreement, judge, ruleAgreement, sorted, validateTrades } from './subset.mjs';

const node = (target, extra = {}) => ({ target, any: [], all: [], none: [], impact: 'serious', html: '<x>', ...extra });
const rule = (id, nodes, extra = {}) => ({ id, impact: 'serious', tags: [], description: 'd', help: 'h', helpUrl: 'u', nodes, ...extra });
const results = (groups) => ({ inapplicable: [], passes: [], incomplete: [], violations: [], toolOptions: {}, ...groups });

const exact = results({
  violations: [rule('image-alt', [node(['#a']), node(['#b'])])],
  passes: [rule('image-alt', [node(['#c'])]), rule('blink', [node(['#d'])])],
});

describe('fastOnlyViolations', () => {
  it('is empty when fast reports the same or fewer violations', () => {
    expect(fastOnlyViolations(exact, exact)).toEqual([]);
    const missed = results({ violations: [rule('image-alt', [node(['#a'])])], incomplete: [rule('image-alt', [node(['#b'])])] });
    expect(fastOnlyViolations(exact, missed)).toEqual([]);
  });

  it('names a node fast reports that exact does not, on a known rule or a new one', () => {
    const extra = results({ violations: [rule('image-alt', [node(['#a']), node(['#b']), node(['#c'])]), rule('blink', [node(['#d'])])] });
    expect(fastOnlyViolations(exact, extra)).toEqual(['blink ["#d"]', 'image-alt ["#c"]']);
  });

  it('keys frame targets and target-less nodes', () => {
    const framed = results({ violations: [rule('x', [node(['iframe', '#a']), node(undefined)])] });
    expect(fastOnlyViolations(results({}), framed)).toEqual(['x *', 'x ["iframe","#a"]']);
  });
});

describe('ruleAgreement', () => {
  it('ignores human-readable fields and toolOptions', () => {
    const reworded = results({ ...exact, toolOptions: { fast: true } });
    reworded.passes = [rule('image-alt', [node(['#c'])], { help: 'other' }), rule('blink', [node(['#d'], { failureSummary: 'x' })])];
    expect(ruleAgreement(exact, reworded)).toEqual([
      { id: 'blink', identical: true, sameNodes: true },
      { id: 'image-alt', identical: true, sameNodes: true },
    ]);
  });

  it('tells a changed check result from a changed node set', () => {
    const data = results({ ...exact, passes: [rule('image-alt', [node(['#c'], { impact: null })]), rule('blink', [node(['#d'])])] });
    expect(ruleAgreement(exact, data)[1]).toEqual({ id: 'image-alt', identical: false, sameNodes: true });
    const moved = results({ ...exact, violations: [rule('image-alt', [node(['#a'])])], incomplete: [rule('image-alt', [node(['#b'])])] });
    expect(ruleAgreement(exact, moved)[1]).toEqual({ id: 'image-alt', identical: false, sameNodes: false });
    expect(ruleAgreement(exact, results({ passes: [rule('blink', [node(['#d'])])] }))[1]).toEqual({ id: 'image-alt', identical: false, sameNodes: false });
  });
});

describe('count and judge', () => {
  const tally = sorted(count(count({}, [{ id: 'b', identical: true, sameNodes: true }]), [{ id: 'b', identical: false, sameNodes: true }, { id: 'a', identical: true, sameNodes: true }]));

  it('tallies runs per rule in id order', () => {
    expect(tally).toEqual({ a: { runs: 1, identical: 1, sameNodes: 1 }, b: { runs: 2, identical: 1, sameNodes: 2 } });
    expect(Object.keys(tally)).toEqual(['a', 'b']);
  });

  it('fails a fast-only violation, an untraded difference and a stale committed tally', () => {
    const v = [{ case: 'image-alt/1', mode: 'rule', key: 'image-alt ["#c"]' }];
    expect(judge({ violations: v, tally: {}, trades: [], committed: null })).toEqual(['image-alt/1 [rule] image-alt ["#c"]: violation in fast mode only']);
    expect(judge({ violations: [], tally, trades: [], committed: tally })).toEqual(['b: fast differs from exact on 1 of 2 runs, but no trade in trades.json lists it']);
    expect(judge({ violations: [], tally, trades: [{ id: 't', rules: ['b'], gives: 'g' }], committed: tally })).toEqual([]);
    expect(judge({ violations: [], tally, trades: [{ id: 't', rules: ['b'], gives: 'g' }], committed: { a: tally.a } })).toHaveLength(1);
  });
});

describe('formatAgreement', () => {
  it('writes one line per rule, in id order, and parses back to the same data', () => {
    const m = { modes: ['rule'], runs: 2, rules: { b: { runs: 2, identical: 2, sameNodes: 2 }, a: { runs: 1, identical: 1, sameNodes: 1 } } };
    const text = formatAgreement(m);
    expect(text.split('\n')[4]).toBe('  "a": {"runs":1,"identical":1,"sameNodes":1},');
    expect(JSON.parse(text)).toEqual(m);
  });
});

describe('validateTrades', () => {
  it('accepts an empty list and complete entries', () => {
    expect(validateTrades([])).toEqual([]);
    expect(validateTrades([{ id: 't', rules: ['image-alt'], gives: 'g' }])).toHaveLength(1);
  });
  it.each([
    [{}, 'without an id'],
    [{ id: 't', rules: [], gives: 'g' }, '`rules` must list rule ids'],
    [{ id: 't', rules: ['x'] }, '`gives` must say what it gives up'],
  ])('rejects %j', (t, message) => {
    expect(() => validateTrades([t])).toThrow(message);
  });
  it('rejects duplicate ids and a non-array', () => {
    expect(() => validateTrades([{ id: 't', rules: ['x'], gives: 'g' }, { id: 't', rules: ['x'], gives: 'g' }])).toThrow('duplicate trade t');
    expect(() => validateTrades({})).toThrow('must be an array');
  });
});

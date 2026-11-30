import { describe, expect, it } from 'vitest';
import { readFixture } from './fixture.mjs';

// Synthetic fixtures written for these tests (the shape docs/spec/integration-fixtures.md §2
// describes), never the reference's.
describe('readFixture', () => {
  it('reads the rule and every group present, as target arrays', () => {
    const f = readFixture(JSON.stringify({ description: 'x tests', rule: 'x', violations: [['#a'], ['#f', '#b']], passes: [['#c']] }), 'x/x.json');
    expect(f.rule).toBe('x');
    expect(f.groups).toEqual({ violations: [['#a'], ['#f', '#b']], passes: [['#c']] });
    expect(f.unknownKeys).toEqual([]);
  });
  it('treats absent groups as not asserted and lists unknown keys without failing', () => {
    const f = readFixture(JSON.stringify({ rule: 'x', incomplete: [], extra: 1 }), 'x/x.json');
    expect(f.groups).toEqual({ incomplete: [] });
    expect(f.unknownKeys).toEqual(['extra']);
  });
  it('fails fast on a fixture without a rule id', () => {
    expect(() => readFixture('{"passes": []}', 'y/y.json')).toThrow(/y\/y\.json: no rule id/);
  });
  it('fails fast on a node reference that is not an array of strings', () => {
    expect(() => readFixture('{"rule": "x", "passes": ["#a"]}', 'y/y.json')).toThrow(/y\/y\.json: passes\[0\] is not a target/);
  });
});

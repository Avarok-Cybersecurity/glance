// The results rows: they appear when queued, fill in place, and the ones still waiting are marked
// when a run stops; sorting puts rows without a value last.
import { describe, expect, it } from 'vitest';
import type { PageScore } from '../../src/core/score.js';
import { progressOf, Rows, sortRows, type Scanned } from '../../src/web/rows.js';

const done = (score: number | null): Scanned => ({
  kind: 'done', title: `Page ${score}`, thumbnail: '/t', violations: [], elements: 1,
  score: { score, wFail: 0, wTotal: 1, counts: { critical: 0, serious: 0, moderate: 0, minor: 0 }, incompleteNodes: 0, topRules: [] } as PageScore,
});

describe('Rows', () => {
  it('lists each page once, in queue order, and fills a row in place under its final address', () => {
    const rows = new Rows();
    expect(rows.queue('https://a.example/')).toBe(true);
    expect(rows.queue('https://a.example/b')).toBe(true);
    expect(rows.queue('https://a.example/')).toBe(false);
    rows.set('https://a.example/b', { kind: 'scanning' }, 'https://a.example/b');
    rows.set('https://a.example/b', done(90), 'https://a.example/b/');
    expect(rows.all.map((r) => [r.order, r.url, r.state.kind])).toEqual([[1, 'https://a.example/', 'queued'], [2, 'https://a.example/b/', 'done']]);
    expect([rows.size, rows.finished, rows.scanned.length]).toEqual([2, 1, 1]);
  });

  it('refuses to change a row that is finished, or one never queued', () => {
    const rows = new Rows();
    rows.queue('https://a.example/');
    rows.set('https://a.example/', done(50), 'https://a.example/');
    expect(() => rows.set('https://a.example/', { kind: 'unscanned', reason: 'x' }, 'https://a.example/')).toThrow(/already done/);
    expect(() => rows.set('https://a.example/z', { kind: 'scanning' }, 'https://a.example/z')).toThrow(/no row/);
  });

  it('marks every waiting or scanning row as not scanned when the run stops, keeping finished rows', () => {
    const rows = new Rows();
    for (const p of ['a', 'b', 'c']) rows.queue(`https://a.example/${p}`);
    rows.set('https://a.example/a', done(80), 'https://a.example/a');
    rows.set('https://a.example/b', { kind: 'scanning' }, 'https://a.example/b');
    rows.stopPending('free limit reached');
    expect(rows.all.map((r) => r.state)).toEqual([done(80), { kind: 'unscanned', reason: 'free limit reached' }, { kind: 'unscanned', reason: 'free limit reached' }]);
    expect(rows.finished).toBe(3);
  });
});

describe('sortRows', () => {
  it('puts rows without a score last in both directions', () => {
    const rows = new Rows();
    for (const p of ['a', 'b', 'c']) rows.queue(`https://a.example/${p}`);
    rows.set('https://a.example/b', done(40), 'https://a.example/b');
    rows.set('https://a.example/c', done(90), 'https://a.example/c');
    const order = (dir: 'ascending' | 'descending') => sortRows(rows.all, 'score', dir).map((r) => r.url.slice(-1));
    expect(order('descending')).toEqual(['c', 'b', 'a']);
    expect(order('ascending')).toEqual(['b', 'c', 'a']);
  });
});

describe('progressOf', () => {
  it('fills the bar with scanned pages only, and counts the rest in words', () => {
    const rows = new Rows();
    for (const p of ['a', 'b', 'c', 'd']) rows.queue(`https://a.example/${p}`);
    expect(progressOf(rows.all)).toEqual({ value: 0, max: 4, text: '0 of 4 pages scanned' });
    rows.set('https://a.example/a', done(80), 'https://a.example/a');
    expect(progressOf(rows.all)).toEqual({ value: 1, max: 4, text: '1 of 4 pages scanned' });
    rows.stopPending('free limit reached');
    expect(progressOf(rows.all)).toEqual({ value: 1, max: 4, text: '1 of 4 pages scanned; 3 not scanned (free limit reached)' });
  });

  it('names no reason when the pages not scanned have different ones', () => {
    const rows = new Rows();
    rows.queue('https://a.example/a');
    rows.queue('https://a.example/b');
    rows.set('https://a.example/a', { kind: 'unscanned', reason: 'the page did not answer' }, 'https://a.example/a');
    rows.stopPending('cancelled');
    expect(progressOf(rows.all).text).toBe('0 of 2 pages scanned; 2 not scanned');
    const one = new Rows();
    one.queue('https://a.example/');
    expect(progressOf(one.all)).toEqual({ value: 0, max: 1, text: '0 of 1 page scanned' });
  });
});

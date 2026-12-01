import { describe, expect, it } from 'vitest';
import { compatRow, knownFor } from './compat-row.mjs';

const rule = (over) => ({ id: 'list', impact: 'serious', enabled: true, implemented: true, actIds: [], ...over });
const entry = (over) => ({ case: 'list/01', mode: 'default', rule: 'list', node: ['ul'], reason: 'r', ...over });

describe('compatRow', () => {
  it('says every case agrees only when known.json lists nothing for the rule', () => {
    const row = compatRow(rule(), [entry({ rule: 'listitem' })], []);
    expect(row).toContain('**same**');
    expect(row).toContain('every case agrees');
  });

  it('marks a rule with a known difference as differing, with counts', () => {
    const row = compatRow(rule(), [entry(), entry({ node: ['ol'] }), entry({ case: 'list/02' })], []);
    expect(row).toContain('**differs**');
    expect(row).toContain('3 known differences on 2 cases');
    expect(row).not.toContain('every case agrees');
  });

  it('never claims agreement for an unimplemented rule', () => {
    expect(compatRow(rule({ implemented: false }), [], [])).toBe('| `list` | serious | yes | planned |  |');
  });

  it('names the ACT rules', () => {
    expect(compatRow(rule({ actIds: ['abc123'] }), [], [])).toContain('ACT abc123: departures in COMPAT-ACT.md');
  });
});

describe('knownFor', () => {
  it('counts entries and distinct cases for one rule only', () => {
    expect(knownFor('list', [entry(), entry({ case: 'list/02' }), entry({ rule: 'x' })])).toEqual({ entries: 2, cases: ['list/01', 'list/02'] });
  });
});

describe('compatRow with real-page differences', () => {
  const real = (over) => ({ page: 'wiki-ww2', rule: 'list', kind: 'k', count: 5, reason: 'r', ...over });
  it('marks a rule differing on recorded pages, with node counts and pages', () => {
    const row = compatRow(rule(), [], [real(), real({ kind: 'j', count: 2 }), real({ page: 'mdn-elements', count: 1 })]);
    expect(row).toContain('**differs**');
    expect(row).toContain('differential suite: every case agrees');
    expect(row).toContain('real pages: 8 nodes on mdn-elements, wiki-ww2 (conformance/real-pages/known.json, see COMPAT-REAL-PAGES.md)');
  });
  it('stays the same with no real-page entry for the rule', () => {
    expect(compatRow(rule(), [], [real({ rule: 'x' })])).toContain('**same**');
  });
});

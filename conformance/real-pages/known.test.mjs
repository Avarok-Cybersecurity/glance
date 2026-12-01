import { describe, expect, it } from 'vitest';
import { judge } from './known.mjs';

const found = (over) => ({ page: 'p', rule: 'x', kind: 'incomplete bgOverlap / passes', count: 3, ...over });
const entry = (over) => ({ ...found(over), reason: 'docs/COMPAT.md, Known differences: x' });

describe('real-pages known differences', () => {
  it('allows exactly the listed kinds at their listed counts', () => {
    expect(judge([found()], [entry()], ['p'])).toEqual([]);
  });

  it('fails an unlisted kind and a listed kind whose count changed', () => {
    expect(judge([found(), found({ kind: 'passes / none', count: 1 })], [entry({ count: 2 })], ['p'])).toEqual([
      'p x "incomplete bgOverlap / passes": 3 nodes, known.json lists 2',
      'p x "passes / none": 1 node, not in known.json',
    ]);
  });

  it('fails a listed kind that no longer occurs, on pages that ran only', () => {
    expect(judge([], [entry(), entry({ page: 'q' })], ['p'])).toEqual(['p x "incomplete bgOverlap / passes": listed in known.json but agrees now']);
  });

  it('judges only the rules asked for', () => {
    expect(judge([], [entry()], ['p'], new Set(['y']))).toEqual([]);
  });
});

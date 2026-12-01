import { describe, expect, it } from 'vitest';
import { compareResults, index, kinds } from './nodes.mjs';

const node = (target, extra = {}) => ({ target: [target], html: `<p id="${target}">`, any: [], all: [], none: [], impact: null, ...extra });
const rule = (id, nodes) => ({ id, impact: null, tags: [], nodes });
const results = (groups) => ({ passes: [], violations: [], incomplete: [], inapplicable: [], ...groups });

describe('index', () => {
  it('keeps a rule split across groups once, its nodes tagged with their group', () => {
    const r = index(results({ passes: [rule('x', [node('#a')])], violations: [rule('x', [node('#b')])] }));
    const x = r.get('x');
    expect([...x.groups.keys()]).toEqual(['passes', 'violations']);
    expect(x.nodes.get('["#b"]')).toEqual([{ group: 'violations', node: node('#b') }]);
  });
});

describe('compareResults', () => {
  const ref = results({ passes: [rule('x', [node('#a'), node('#b')])], inapplicable: [rule('y', [])] });

  it('reports nothing when both engines agree node for node', () => {
    expect(compareResults(ref, structuredClone(ref))).toEqual([]);
  });

  it('names a node one engine lacks and one it moved to another outcome', () => {
    const ours = results({ passes: [rule('x', [node('#a')])], violations: [rule('x', [node('#b')]), rule('y', [node('#c')])] });
    const [x, y] = compareResults(ref, ours);
    expect(x.lines).toContain('node ["#b"]: reference passes, glance violations');
    expect([y.onlyRef, y.onlyOurs]).toEqual([0, 1]);
    expect(y.lines).toContain('node ["#c"]: reference none, glance violations');
  });

  it('compares node fields with the differential rules, ignoring messages', () => {
    const ours = results({ passes: [rule('x', [node('#a', { failureSummary: 'other words' }), node('#b', { html: '<p>' })])], inapplicable: [rule('y', [])] });
    const [x] = compareResults(ref, ours);
    expect(x.lines).toEqual(['node ["#b"] $.html: reference "<p id=\\"#b\\">", glance "<p>"']);
  });

  it('keeps only the rules asked for', () => {
    const ours = results({ passes: [rule('x', [node('#a')])], inapplicable: [rule('y', [])] });
    expect(compareResults(ref, ours, new Set(['y']))).toEqual([]);
  });
});

describe('kinds', () => {
  const check = (id, data = null) => ({ id, data, relatedNodes: [] });
  const ref = results({
    passes: [rule('x', [node('#a', { any: [check('style')] }), node('#b'), node('#d')])],
    incomplete: [rule('x', [node('#c', { any: [check('colour', { messageKey: 'bgOverlap' }), check('style', { messageKey: 'pseudo' })] })])],
  });

  it('names each differing node by its two outcomes, counted per rule', () => {
    const ours = results({ passes: [rule('x', [node('#a', { any: [check('colour'), check('style')] }), node('#b'), node('#c'), node('#d', { html: '<i>' })])] });
    expect(kinds(ref, ours)).toEqual([
      { rule: 'x', kind: 'incomplete bgOverlap / passes', count: 1 },
      { rule: 'x', kind: 'passes, checks style / colour,style', count: 1 },
      { rule: 'x', kind: 'passes, node fields', count: 1 },
    ]);
  });

  it('counts nodes one engine does not report as none', () => {
    const ours = results({ passes: [rule('x', [node('#a', { any: [check('style')] }), node('#b'), node('#d')])] });
    expect(kinds(ref, ours)).toEqual([{ rule: 'x', kind: 'incomplete bgOverlap / none', count: 1 }]);
  });

  it('reports nothing when the engines agree, and only the rules asked for', () => {
    expect(kinds(ref, structuredClone(ref))).toEqual([]);
    expect(kinds(ref, results({}), new Set(['y']))).toEqual([]);
  });
});

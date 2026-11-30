import { describe, expect, it } from 'vitest';
import { compareResults, index } from './nodes.mjs';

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

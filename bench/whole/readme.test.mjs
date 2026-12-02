// The README's benchmark numbers come from the same cells as the charts: the headline is exact
// mode under `common`, fast mode is a separate, labelled column, and the marker blocks are
// replaced in place (a block between lines, a table cell within its line).
import { describe, expect, it } from 'vitest';
import { cells } from './chart.mjs';
import { fill, readmeBlocks, speedRange } from './readme.mjs';

const stat = (m) => ({ median: m, samples: [m] });
const line = (workload, engine, run, extra = {}) => ({
  workload, config: 'common', engine, rules: 64, elements: 293, valid: true, load1: { max: 3 },
  nodes: { violations: 1, passes: 2, incomplete: 0 }, run_ms: stat(run), inject_ms: stat(10), end_to_end_ms: stat(run + 10),
  machine: 'M3', chromium: '1', node: 'v22', versions: { glance: '0.1.0', 'axe-core': '4.14.1' }, ...extra,
});
const both = [line('wiki-ww2', 'axe-core', 1000), line('wiki-ww2', 'glance', 400), line('mdn-elements', 'axe-core', 300), line('mdn-elements', 'glance', 150)];

describe('README benchmark blocks', () => {
  it('states the exact-mode range under common as the headline', () => {
    const b = readmeBlocks(cells(both));
    expect(b.faq).toContain('2.0–2.5×');
    expect(b['speed-glance']).toContain('2.0–2.5×');
    expect(b['speed-glance']).not.toContain('\n');
    expect(b.faq).not.toContain('\n');
    expect(b['speed-axe']).toBe('the baseline');
    expect(b.claim).toContain('2 recorded pages');
    expect(b.badge).toContain('2.0%E2%80%932.5%C3%97');
  });
  it('shows fast mode in its own labelled column, and a dash where it was not measured', () => {
    const fast = line('wiki-ww2', 'glance', 250, { config: 'common-fast' });
    const s = readmeBlocks(cells([...both, fast])).summary;
    expect(s).toContain('glance fast mode');
    expect(s).toContain('| wiki-ww2 | 293 | 1000 | 400 | 2.50× | 250 | 4.00× |');
    expect(s).toContain('| mdn-elements | 293 | 300 | 150 | 2.00× | — | — |');
    expect(readmeBlocks(cells([...both, fast])).faq).toContain('2.0–2.5×');
  });
  it('gives the exact and the fast-mode range from the records, the exact one being what the README states', () => {
    const fast = [line('wiki-ww2', 'glance', 250, { config: 'common-fast' }), line('mdn-elements', 'glance', 100, { config: 'common-fast' })];
    expect(speedRange([...both, ...fast], 'common')).toEqual({ range: '2.0–2.5×', pages: 2 });
    expect(speedRange([...both, ...fast], 'common-fast')).toEqual({ range: '3.0–4.0×', pages: 2 });
    expect(readmeBlocks(cells(both))['speed-glance']).toContain(`${speedRange(both, 'common').range} faster`);
    expect(() => speedRange(both, 'common-fast')).toThrow(/no workload has axe-core under common and glance under common-fast/);
  });
  it('replaces a block between its lines and a cell within its line, and fails on missing markers', () => {
    const text = 'a\n<!-- bench-x:begin (g) -->\nold\n<!-- bench-x:end -->\n| <!-- bench-y:begin (g) -->old<!-- bench-y:end --> |\n';
    const out = fill(text, { x: 'new\nlines', y: 'cell' }, 'g', 'README.md');
    expect(out).toBe('a\n<!-- bench-x:begin (g) -->\nnew\nlines\n<!-- bench-x:end -->\n| <!-- bench-y:begin (g) -->cell<!-- bench-y:end --> |\n');
    expect(fill(out, { x: 'new\nlines', y: 'cell' }, 'g', 'README.md')).toBe(out);
    expect(() => fill('none', { x: '1' }, 'g', 'README.md')).toThrow(/README.md: markers missing: bench-x/);
  });
});

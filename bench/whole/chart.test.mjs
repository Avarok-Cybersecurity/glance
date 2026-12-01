// The chart reads only valid lines, the last per cell, from one machine, and draws
// deterministic, escaped output.
import { describe, expect, it } from 'vitest';
import { cells, svg, table } from './chart.mjs';

const theme = { bg: '#fff', fg: '#000', muted: '#555', line: '#ddd', g1: '#60c', g2: '#b50' };
const stat = (m) => ({ median: m, samples: [m] });
const line = (engine, run, extra = {}) => ({
  workload: 'app-small', config: 'common', engine, rules: 64, elements: 293, valid: true, load1: { max: 3 },
  nodes: { violations: 1, passes: 2, incomplete: 0 }, run_ms: stat(run), inject_ms: stat(10), end_to_end_ms: stat(run + 10), machine: 'M <test>', chromium: '1', node: 'v22',
  versions: { glance: '0.1.0', 'axe-core': '4.14.1' }, ...extra,
});

describe('bench charts', () => {
  it('takes the last valid line per cell and reports the run speed-up', () => {
    const c = cells([line('glance', 50), line('glance', 20), line('glance', 1, { valid: false }), line('axe-core', 40)]);
    expect(c.get('app-small', 'common', 'glance').run_ms.median).toBe(20);
    expect(table(c)).toContain('| app-small | common | glance | 64 | 20.0 | 10.0 | 30.0 | 2.00× | yes | 3 |');
  });
  it('reports common-fast as glance fast mode against axe-core under common', () => {
    const c = cells([line('axe-core', 40), line('glance', 20), line('glance', 10, { config: 'common-fast' })]);
    expect(table(c)).toContain('| app-small | common-fast (glance fast mode) | glance | 64 | 10.0 | 10.0 | 20.0 | 4.00× | yes | 3 |');
    expect(table(c)).not.toMatch(/common-fast[^\n]*axe-core/);
    expect(svg(c, theme)).toContain('common, fast mode');
  });
  it('refuses lines from two machines, and an input with no valid line', () => {
    expect(() => cells([line('glance', 1), line('axe-core', 1, { machine: 'other' })])).toThrow(/mix machines/);
    expect(() => cells([line('glance', 1, { valid: false })])).toThrow(/no valid/);
  });
  it('draws the same escaped SVG every time', () => {
    const c = cells([line('glance', 20), line('axe-core', 40)]);
    const a = svg(c, theme);
    expect(svg(c, theme)).toBe(a);
    expect(a).toContain('M &lt;test&gt;');
    expect(a).not.toContain('<test>');
  });
  it('matches counts on the per-group node counts, whatever the rule counts say', () => {
    const c = cells([line('glance', 20, { rules: 63 }), line('axe-core', 40)]);
    expect(table(c)).toContain('| app-small | common | glance | 63 | 20.0 | 10.0 | 30.0 | 2.00× | yes | 3 |');
    const d = cells([line('glance', 20, { nodes: { violations: 1, passes: 2, incomplete: 1 } }), line('axe-core', 40)]);
    expect(table(d)).toContain('| 2.00× | no | 3 |');
  });
});

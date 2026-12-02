// A `whole` stat card: a speed-up read through bench/charts.json and the repository's own
// chart.mjs cells(), so the card counts the same lines the README and the charts do.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { cells } from '../../bench/whole/chart.mjs';
import { benchFiles, deriveStat, wholeInputs } from '../lib/bench.mjs';
import { refresh } from './fixtures.mjs';

const stat = (m) => ({ median: m, samples: [m] });
const line = (config, engine, run, extra = {}) => JSON.stringify({
  workload: 'wiki-ww2', config, engine, rules: 71, elements: 16918, valid: true, load1: { max: 3 },
  nodes: { violations: 1, passes: 2, incomplete: 0 }, run_ms: stat(run), inject_ms: stat(20), end_to_end_ms: stat(run + 20),
  machine: 'M3', chromium: '1', node: 'v22', versions: { glance: '0.1.0', 'axe-core': '4.14.1' }, ...extra,
});
const whole = (ours, extra = {}) => ({
  label: 'faster', sub: '{ours} vs {theirs} ms',
  whole: { charts: 'bench/charts.json', module: 'bench/whole/chart.mjs', workload: 'wiki-ww2', ours, theirs: { config: 'common', engine: 'axe-core' }, metric: 'run_ms.median', better: 'lower', ...extra },
});
const exact = whole({ config: 'common', engine: 'glance' });
const fast = whole({ config: 'common-fast', engine: 'glance' }, { unmeasured: 'fast mode is measured at launch' });
const files = (...lines) => ({
  'bench/charts.json': JSON.stringify({ inputs: ['bench/results/w.jsonl'], svg: 'x', table: 'y' }),
  'bench/results/w.jsonl': lines.join('\n'),
});
const modules = { 'bench/whole/chart.mjs': { cells } };
const where = 'refresh.toml stats[0]';

test('the speed-up is the last valid line per cell, read from the dotted metric, not re-medianed', () => {
  const data = files(line('common', 'axe-core', 1500), line('common', 'glance', 900), line('common', 'glance', 600), line('common', 'glance', 1, { valid: false }));
  assert.deepEqual(deriveStat(exact, data, where, modules), { value: '2.5×', label: 'faster', sub: '600.0 vs 1.5k ms' });
});

test('a fast-mode card divides axe-core under common by glance under common-fast', () => {
  const data = files(line('common', 'axe-core', 1500), line('common', 'glance', 600), line('common-fast', 'glance', 500));
  assert.equal(deriveStat(fast, data, where, modules).value, '3.0×');
});

test('a cell with no line shows the stated unmeasured text, or is an error when none is stated', () => {
  const data = files(line('common', 'axe-core', 1500), line('common', 'glance', 600));
  assert.deepEqual(deriveStat(fast, data, where, modules), { value: '—', label: 'faster', sub: 'fast mode is measured at launch' });
  const strict = whole({ config: 'common-fast', engine: 'glance' });
  assert.throws(() => deriveStat(strict, data, where, modules), /stats\[0\]: no valid line for wiki-ww2 common-fast glance/);
});

test('a metric path that is not a number, or a module not loaded, is an error naming the stat', () => {
  const data = files(line('common', 'axe-core', 1500), line('common', 'glance', 600));
  assert.throws(() => deriveStat({ ...exact, whole: { ...exact.whole, metric: 'run_ms' } }, data, where, modules), /stats\[0\]: run_ms is not a number/);
  assert.throws(() => deriveStat(exact, data, where, {}), /stats\[0\]: bench\/whole\/chart\.mjs was not loaded/);
});

test('charts.json and every input it lists are read', () => {
  const r = refresh();
  r.stats[0] = exact;
  assert.ok(benchFiles(r).includes('bench/charts.json'));
  assert.deepEqual(wholeInputs(r, files()), ['bench/results/w.jsonl']);
  assert.throws(() => wholeInputs(r, { 'bench/charts.json': '{}' }), /bench\/charts\.json: inputs must list files/);
});

// A `range` stat card: the speed-up range across every recorded page, read through bench/charts.json
// and the repository's speedRange() (bench/whole/readme.mjs), the function the README's range uses.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { speedRange } from '../../bench/whole/readme.mjs';
import { benchFiles, deriveStat, statModules, wholeInputs } from '../lib/bench.mjs';
import { refresh } from './fixtures.mjs';

const stat = (m) => ({ median: m, samples: [m] });
const line = (workload, config, engine, run) => JSON.stringify({
  workload, config, engine, rules: 71, elements: 100, valid: true, load1: { max: 3 },
  nodes: { violations: 1, passes: 2, incomplete: 0 }, run_ms: stat(run), inject_ms: stat(20), end_to_end_ms: stat(run + 20),
  machine: 'M3', chromium: '1', node: 'v22', versions: { glance: '0.1.0', 'axe-core': '4.14.1' },
});
const card = (ours) => ({ label: 'faster', sub: 'across {pages}, small to large', range: { charts: 'bench/charts.json', module: 'bench/whole/readme.mjs', ours } });
const files = {
  'bench/charts.json': JSON.stringify({ inputs: ['bench/results/w.jsonl'], svg: 'x', table: 'y' }),
  'bench/results/w.jsonl': [
    line('wiki-ww2', 'common', 'axe-core', 1500), line('wiki-ww2', 'common', 'glance', 500), line('wiki-ww2', 'common-fast', 'glance', 300),
    line('app-small', 'common', 'axe-core', 60), line('app-small', 'common', 'glance', 40), line('app-small', 'common-fast', 'glance', 40),
  ].join('\n'),
};
const modules = { 'bench/whole/readme.mjs': { speedRange } };
const where = 'refresh.toml stats[0]';

test('the card shows the range across every page, and counts the pages in the sub-line', () => {
  assert.deepEqual(deriveStat(card('common'), files, where, modules), { value: '1.5–3.0×', label: 'faster', sub: 'across 2 recorded pages, small to large' });
  assert.equal(deriveStat(card('common-fast'), files, where, modules).value, '1.5–5.0×');
});

test('a module that is not loaded, or has no speedRange(), is an error naming the stat', () => {
  assert.throws(() => deriveStat(card('common'), files, where, {}), /stats\[0\]: bench\/whole\/readme\.mjs was not loaded/);
  assert.throws(() => deriveStat(card('common'), files, where, { 'bench/whole/readme.mjs': {} }), /stats\[0\]: bench\/whole\/readme\.mjs has no speedRange\(\)/);
});

test('a configuration no page was measured under is an error naming the stat', () => {
  assert.throws(() => deriveStat(card('full'), files, where, modules), /stats\[0\]: no workload has axe-core under common and glance under full/);
});

test('the charts file, its inputs and the module are what build.mjs reads and imports', () => {
  const r = refresh();
  r.stats[0] = card('common');
  assert.ok(benchFiles(r).includes('bench/charts.json'));
  assert.deepEqual(wholeInputs(r, files), ['bench/results/w.jsonl']);
  assert.deepEqual(statModules(r), ['bench/whole/readme.mjs']);
});

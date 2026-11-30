// color-contrast alone, glance against the reference (run as a black box: only its published
// `source` string is injected, as conformance/differential does), in Chromium. Each run gets a
// fresh page; the median of REPS runs after one warm-up is recorded as JSONL with the load
// average and the machine.
//   node bench/contrast/run.mjs [stress|mdn-elements|wiki-ww2|whatwg-parsing]...
// The HAR pages are replayed from GLANCE_HAR_DIR (the phase-0 recordings).
import { appendFileSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { loadavg } from 'node:os';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { PAGES } from '../phase0/pages.mjs';
import { stressPage } from './stress.mjs';

const require = createRequire(import.meta.url);
const ROOT = resolve(import.meta.dirname, '../..');
const SOURCES = {
  reference: require('axe-core').source,
  glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8'),
};
const REPS = Number(process.env.REPS ?? 5);
const HAR_DIR = process.env.GLANCE_HAR_DIR;
const MACHINE = process.env.GLANCE_MACHINE;
if (!HAR_DIR || !MACHINE) throw new Error('set GLANCE_HAR_DIR and GLANCE_MACHINE');
const OUT = resolve(ROOT, `bench/results/contrast-${new Date().toISOString().slice(0, 10)}.jsonl`);
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const r2 = (x) => Math.round(x * 100) / 100;

async function open(browser, id) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  if (id === 'stress') {
    await page.setContent(stressPage(), { waitUntil: 'load' });
  } else {
    const { url } = PAGES.find((p) => p.id === id);
    await context.routeFromHAR(resolve(HAR_DIR, `${id}.har`), { notFound: 'abort' });
    await page.goto(url, { waitUntil: 'load' });
    await page.waitForTimeout(500);
  }
  return { context, page };
}

// `full` is the rule as a caller runs it; `noSelectors` skips target selectors (the public
// `selectors: false` option), which isolates the rule from selector generation.
const CONFIGS = {
  full: { runOnly: ['color-contrast'] },
  noSelectors: { runOnly: ['color-contrast'], selectors: false },
};

async function once(browser, id, tool, config) {
  const { context, page } = await open(browser, id);
  await page.evaluate(SOURCES[tool]);
  const out = await page.evaluate(async (options) => {
    const t = performance.now();
    const res = await window.axe.run(document, options);
    const ms = performance.now() - t;
    const n = (g) => res[g].reduce((s, x) => s + x.nodes.length, 0);
    return { ms, passes: n('passes'), violations: n('violations'), incomplete: n('incomplete'),
      elements: document.getElementsByTagName('*').length };
  }, CONFIGS[config]);
  await context.close();
  return out;
}

const ids = process.argv.slice(2).length ? process.argv.slice(2) : ['stress', ...PAGES.map((p) => p.id)];
const browser = await chromium.launch();
const configs = (process.env.CONFIGS ?? 'full,noSelectors').split(',');
for (const id of ids) for (const config of configs) {
  const row = { date: new Date().toISOString(), machine: MACHINE, page: id, rule: 'color-contrast', config, reps: REPS,
    loadavgStart: loadavg().map(r2) };
  for (const tool of ['reference', 'glance']) {
    const runs = [];
    for (let i = 0; i <= REPS; i++) {
      const o = await once(browser, id, tool, config);
      if (i) runs.push(o);
    }
    const last = runs[runs.length - 1];
    row.elements = last.elements;
    row[tool] = { medianMs: r2(median(runs.map((o) => o.ms))), samplesMs: runs.map((o) => r2(o.ms)),
      passes: last.passes, violations: last.violations, incomplete: last.incomplete };
  }
  row.speedup = r2(row.reference.medianMs / row.glance.medianMs);
  row.loadavgEnd = loadavg().map(r2);
  appendFileSync(OUT, JSON.stringify(row) + '\n');
  console.log(JSON.stringify(row));
}
await browser.close();

// The six visual rules, each alone, glance against the reference (injected as a black box:
// only its published `source` string, as conformance/differential does), on the phase-0 HAR
// pages in Chromium. Same method as bench/contrast/run.mjs: a fresh context and page per run,
// one warm-up, the median of REPS, one JSONL row per (page, rule, config) holding both engines,
// the speed-up, the load average before and after, and the machine.
//   GLANCE_HAR_DIR=... GLANCE_MACHINE=... node bench/glance/visual.mjs [rule...]
// Configs: `full` is the rule as a caller runs it; `noSelectors` passes `selectors: false`,
// isolating the rule from selector generation. CONFIGS=full limits the run.
import { appendFileSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { loadavg } from 'node:os';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { PAGES } from '../phase0/pages.mjs';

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
const OUT = resolve(ROOT, `bench/results/visual-${new Date().toISOString().slice(0, 10)}.jsonl`);
const RULES = process.argv.slice(2).length
  ? process.argv.slice(2)
  : ['target-size', 'link-in-text-block', 'avoid-inline-spacing', 'css-orientation-lock',
    'scrollable-region-focusable', 'meta-viewport'];
const configs = (process.env.CONFIGS ?? 'full,noSelectors').split(',');
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const r2 = (x) => Math.round(x * 100) / 100;

async function once(browser, id, tool, options) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  const { url } = PAGES.find((p) => p.id === id);
  await context.routeFromHAR(resolve(HAR_DIR, `${id}.har`), { notFound: 'abort' });
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(500);
  await page.evaluate(SOURCES[tool]);
  const out = await page.evaluate(async (opts) => {
    const t = performance.now();
    const res = await window.axe.run(document, opts);
    const ms = performance.now() - t;
    const n = (g) => res[g].reduce((s, x) => s + x.nodes.length, 0);
    return { ms, passes: n('passes'), violations: n('violations'), incomplete: n('incomplete'),
      elements: document.getElementsByTagName('*').length };
  }, options);
  await context.close();
  return out;
}

const browser = await chromium.launch();
for (const { id } of PAGES) for (const rule of RULES) for (const config of configs) {
  const options = config === 'full' ? { runOnly: [rule] } : { runOnly: [rule], selectors: false };
  const row = { date: new Date().toISOString(), machine: MACHINE, page: id, rule, config, reps: REPS,
    loadavgStart: loadavg().map(r2) };
  for (const tool of ['reference', 'glance']) {
    const runs = [];
    for (let i = 0; i <= REPS; i++) {
      const o = await once(browser, id, tool, options);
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
  console.log(`${id} ${rule} ${config}: reference ${row.reference.medianMs} ms, glance ${row.glance.medianMs} ms, x${row.speedup}`);
}
await browser.close();

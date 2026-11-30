// Where glance's time goes in a full run (every rule, axe.getRules()) on each workload: a V8 CPU
// profile of the profile build (same code, function names kept), attributed by attribute.mjs,
// beside glance's own performanceTimer phases. One warm-up run per page first. Profiling slows
// the run; the shares are what this reports, not the absolute time.
//   sh scripts/build-wasm.sh --names <dir> && node scripts/build-js.mjs --profile <dir>
//   GLANCE_HAR_DIR=<phase-0 HARs> node bench/whole/profile.mjs <dir> [workload]...
// Writes bench/results/profile-<date>.json.
import { readFileSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { WORKLOADS } from '../pages.mjs';
import { attribute } from './attribute.mjs';
import { openWorkload } from './open.mjs';

const SAMPLING_US = 100;
const TOP = 15;
const ROOT = resolve(import.meta.dirname, '../..');
const [dir, ...rest] = process.argv.slice(2);
const HAR_DIR = process.env.GLANCE_HAR_DIR;
if (!dir || !HAR_DIR) throw new Error('usage: GLANCE_HAR_DIR=<dir> node bench/whole/profile.mjs <profile-build-dir> [workload]...');
const BUNDLE_URL = 'glance-profile.js';
const bundle = readFileSync(resolve(dir, 'glance.js'), 'utf8');
const SOURCE = `${bundle}\n//# sourceURL=${BUNDLE_URL}`;
const ids = rest.length ? rest : Object.keys(WORKLOADS);

async function fullRun(page) {
  return page.evaluate(async () => {
    const values = window.axe.getRules().map((r) => r.ruleId);
    const t = performance.now();
    await window.axe.run(document, { runOnly: { type: 'rule', values }, performanceTimer: true });
    return { ms: performance.now() - t, ruleIds: values, elements: document.getElementsByTagName('*').length };
  });
}

const browser = await chromium.launch();
const out = { date: new Date().toISOString(), sampling_us: SAMPLING_US, load1_start: os.loadavg()[0], chromium: browser.version(), workloads: {} };
const pct = (x, total) => Math.round((x / total) * 1000) / 10;
const r1 = (x) => Math.round(x * 10) / 10;
try {
  for (const id of ids) {
    const warm = await openWorkload(browser, id, HAR_DIR);
    await warm.page.evaluate(SOURCE);
    await fullRun(warm.page);
    await warm.context.close();
    const { context, page } = await openWorkload(browser, id, HAR_DIR);
    const phases = [];
    page.on('console', (m) => { const t = m.text(); if (t.startsWith('glance ')) phases.push(t); });
    await page.evaluate(SOURCE);
    const cdp = await context.newCDPSession(page);
    await cdp.send('Profiler.enable');
    await cdp.send('Profiler.setSamplingInterval', { interval: SAMPLING_US });
    await cdp.send('Profiler.start');
    const run = await fullRun(page);
    const { profile } = await cdp.send('Profiler.stop');
    await context.close();
    const a = attribute(profile, bundle, BUNDLE_URL, run.ruleIds);
    const sorted = (o) => Object.entries(o).sort((x, y) => y[1] - x[1]);
    out.workloads[id] = {
      elements: run.elements, rules: run.ruleIds.length, run_ms_profiled: r1(run.ms), profiled_ms: r1(a.total), phases,
      categories: sorted(a.categories).map(([k, v]) => ({ category: k, ms: r1(v), pct: pct(v, a.total) })),
      hotspots: sorted(a.self).slice(0, TOP).map(([k, v]) => ({ function: k, self_ms: r1(v), pct: pct(v, a.total) })),
    };
    const w = out.workloads[id];
    console.log(`\n== ${id}: ${w.elements} elements, ${w.rules} rules, run ${w.run_ms_profiled} ms under the profiler; ${phases.join('; ')}`);
    for (const c of w.categories.slice(0, 14)) console.log(`  ${String(c.pct).padStart(5)}%  ${String(c.ms).padStart(8)} ms  ${c.category}`);
    console.log('  hotspots (self time):');
    for (const h of w.hotspots.slice(0, 8)) console.log(`  ${String(h.pct).padStart(5)}%  ${String(h.self_ms).padStart(8)} ms  ${h.function.slice(0, 120)}`);
  }
} finally {
  await browser.close();
}
out.load1_end = os.loadavg()[0];
writeFileSync(resolve(ROOT, `bench/results/profile-${out.date.slice(0, 10)}.json`), `${JSON.stringify(out, null, 1)}\n`);

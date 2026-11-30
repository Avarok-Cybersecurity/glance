// Where glance's time goes in a run under `full` (every rule, axe.getRules()) or `common` (the
// rules both engines list, as in run.mjs and floor.mjs) on each workload: a V8 CPU
// profile of the profile build (same code, function names kept), attributed by attribute.mjs,
// beside glance's own performanceTimer phases. One warm-up run per page first. Profiling slows
// the run; the shares are what this reports, not the absolute time.
//   sh scripts/build-wasm.sh --names <dir> && node scripts/build-js.mjs --profile <dir>
//   GLANCE_HAR_DIR=<phase-0 HARs> node bench/whole/profile.mjs <dir> <full|common> [workload]...
// Appends one line per workload to bench/results/profile-<date>.jsonl.
import { appendFileSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { WORKLOADS } from '../pages.mjs';
import { attribute } from './attribute.mjs';
import { SOURCES, commit, load1, outFile } from './env.mjs';
import { commonRules } from './measure.mjs';
import { openWorkload } from './open.mjs';

const SAMPLING_US = 100;
const TOP = 15;
const [dir, config, ...rest] = process.argv.slice(2);
const HAR_DIR = process.env.GLANCE_HAR_DIR;
if (!dir || !HAR_DIR || !['full', 'common'].includes(config)) {
  throw new Error('usage: GLANCE_HAR_DIR=<dir> node bench/whole/profile.mjs <profile-build-dir> <full|common> [workload]...');
}
const BUNDLE_URL = 'glance-profile.js';
const bundle = readFileSync(resolve(dir, 'glance.js'), 'utf8');
const SOURCE = `${bundle}\n//# sourceURL=${BUNDLE_URL}`;
const ids = rest.length ? rest : Object.keys(WORKLOADS);

async function timedRun(page, common) {
  return page.evaluate(async (listed) => {
    const values = listed ?? window.axe.getRules().map((r) => r.ruleId);
    const t = performance.now();
    await window.axe.run(document, { runOnly: { type: 'rule', values }, performanceTimer: true });
    return { ms: performance.now() - t, ruleIds: values, elements: document.getElementsByTagName('*').length };
  }, common);
}

const browser = await chromium.launch();
const COMMON = config === 'common' ? await commonRules(browser, [SOURCES['axe-core'], SOURCE]) : null;
const OUT = outFile('profile');
const sha = commit();
const pct = (x, total) => Math.round((x / total) * 1000) / 10;
const r1 = (x) => Math.round(x * 10) / 10;
try {
  for (const id of ids) {
    const warm = await openWorkload(browser, id, HAR_DIR);
    await warm.page.evaluate(SOURCE);
    await timedRun(warm.page, COMMON);
    await warm.context.close();
    const { context, page } = await openWorkload(browser, id, HAR_DIR);
    const phases = [];
    page.on('console', (m) => { const t = m.text(); if (t.startsWith('glance ')) phases.push(t); });
    const t = performance.now();
    await page.evaluate(SOURCE);
    const injectMs = performance.now() - t;
    const cdp = await context.newCDPSession(page);
    await cdp.send('Profiler.enable');
    await cdp.send('Profiler.setSamplingInterval', { interval: SAMPLING_US });
    await cdp.send('Profiler.start');
    const loadStart = load1();
    const run = await timedRun(page, COMMON);
    const { profile } = await cdp.send('Profiler.stop');
    await context.close();
    const a = attribute(profile, bundle, BUNDLE_URL, run.ruleIds);
    const sorted = (o) => Object.entries(o).sort((x, y) => y[1] - x[1]);
    const w = {
      date: new Date().toISOString(), workload: id, config, sha, sampling_us: SAMPLING_US, chromium: browser.version(),
      load1: { start: loadStart, end: load1() }, inject_ms: r1(injectMs),
      elements: run.elements, rules: run.ruleIds.length, run_ms_profiled: r1(run.ms), profiled_ms: r1(a.total), phases,
      categories: sorted(a.categories).map(([k, v]) => ({ category: k, ms: r1(v), pct: pct(v, a.total) })),
      hotspots: sorted(a.self).slice(0, TOP).map(([k, v]) => ({ function: k, self_ms: r1(v), pct: pct(v, a.total) })),
    };
    appendFileSync(OUT, `${JSON.stringify(w)}\n`);
    console.log(`\n== ${id}: ${w.elements} elements, ${w.rules} rules, run ${w.run_ms_profiled} ms under the profiler; ${phases.join('; ')}`);
    for (const c of w.categories.slice(0, 24)) console.log(`  ${String(c.pct).padStart(5)}%  ${String(c.ms).padStart(8)} ms  ${c.category}`);
    console.log('  hotspots (self time):');
    for (const h of w.hotspots.slice(0, 8)) console.log(`  ${String(h.pct).padStart(5)}%  ${String(h.self_ms).padStart(8)} ms  ${h.function.slice(0, 120)}`);
  }
} finally {
  await browser.close();
}

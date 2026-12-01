// The per-page floor (docs/design/07-bench.md): what glance cannot avoid on a page, namely the
// flattened-tree walk, the computed-style and layout reads a run makes, and one copy of the
// snapshot into wasm memory, with no rule logic. A traced glance run under `common` records its
// reads (js/dev/floor-trace.ts); the floor replays each read once on a fresh page
// (js/dev/floor-entry.ts). Every load is seeded (open.mjs), so the replay builds the rows the trace
// saw; unseeded, wiki-ww2 never matched its plan. Each cell alternates axe-core, glance and the
// floor on fresh pages: one warm-up each, then REPS samples, re-measured when the 1-minute load
// passes LOAD_MAX.
//   GLANCE_HAR_DIR=<phase-0 HARs> GLANCE_MACHINE="<model>" node bench/whole/floor.mjs [workload]...
// Appends kind "engine" (axe-core, glance) and kind "floor" lines to bench/results/floor-<date>.jsonl.
import { build } from 'esbuild';
import { appendFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright';
import { WORKLOADS } from '../pages.mjs';
import { ATTEMPTS, LOAD_MAX, REPS, ROOT, SOURCES, load1, machineFields, outFile, quiet, requiredEnv } from './env.mjs';
import { CITADEL_TAGS, ENGINES, commonRules, median, runInPage, runOptions, sample, summarise } from './measure.mjs';
import { openSeededWorkload } from './open.mjs';

const PHASES = ['walk', 'boundary', 'styles', 'layout', 'total'];
const r2 = (x) => Math.round(x * 100) / 100;

/** Every page the floor run opens, seeded (open.mjs): the replay's load then builds the rows the
 * trace's load saw, on a page that draws ids from Math.random too. */
export const openFloorPage = (browser, id, harDir) => openSeededWorkload(browser, id, harDir);

async function main() {
  const { harDir, model } = requiredEnv();
  const ids = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(WORKLOADS);
  for (const id of ids) if (!(id in WORKLOADS)) throw new Error(`unknown workload ${id}`);
  const FLOOR = (await build({
    entryPoints: [resolve(ROOT, 'js/dev/floor-entry.ts')], bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
  })).outputFiles[0].text;

  const browser = await chromium.launch();
  const COMMON = await commonRules(browser, ENGINES.map((e) => SOURCES[e]));
  const machine = machineFields(browser, model);
  const OUT = outFile('floor');

  /** The reads a glance `common` run makes on `id`, as snapshot rows. */
  async function tracePlan(id) {
    const { context, page } = await openFloorPage(browser, id, harDir);
    await page.evaluate(FLOOR);
    await page.evaluate(() => window.__glanceFloor.trace());
    await page.evaluate(SOURCES.glance);
    await page.evaluate(runInPage, { options: runOptions('common', { tags: CITADEL_TAGS, common: COMMON, all: [] }) });
    const plan = await page.evaluate(() => window.__glanceFloor.plan());
    await context.close();
    return plan;
  }

  /** One floor sample on a fresh page; a recorded page whose row count differs is reloaded. */
  async function floorSample(id, plan) {
    for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
      const { context, page } = await openFloorPage(browser, id, harDir);
      await page.evaluate(FLOOR);
      const t = await page.evaluate((p) => {
        try { return window.__glanceFloor.replay(p); } catch (e) { return { error: String(e) }; }
      }, plan);
      await context.close();
      if (t.error === undefined) return t;
      if (!t.error.includes('rows, the plan has')) throw new Error(t.error);
    }
    throw new Error(`${id}: the page's row count never matched the plan`);
  }

  async function cell(id, plan) {
    const samples = { 'axe-core': [], glance: [], floor: [] };
    const loads = [load1()];
    for (let rep = 0; rep <= REPS; rep++) {
      const order = rep % 2 ? ['floor', ...[...ENGINES].reverse()] : [...ENGINES, 'floor'];
      for (const who of order) {
        let s;
        if (who === 'floor') {
          s = await floorSample(id, plan);
        } else {
          const { context, page } = await openFloorPage(browser, id, harDir);
          s = await sample(page, SOURCES[who], 'common', COMMON);
          await context.close();
        }
        if (rep > 0) samples[who].push(s);
        loads.push(load1());
      }
    }
    return { samples, loads };
  }

  try {
    for (const id of ids) {
      const plan = await tracePlan(id);
      let result;
      for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
        await quiet();
        result = await cell(id, plan);
        if (Math.max(...result.loads) <= LOAD_MAX) break;
        console.log(`${id}: load reached ${Math.max(...result.loads)}, attempt ${attempt} discarded`);
      }
      const { samples, loads } = result;
      const load = { start: loads[0], end: loads[loads.length - 1], max: Math.max(...loads) };
      const base = { date: new Date().toISOString(), workload: id, config: 'common', load1: load, valid: load.max <= LOAD_MAX, ...machine };
      for (const engine of ENGINES) appendFileSync(OUT, `${JSON.stringify({ ...base, kind: 'engine', engine, ...summarise(samples[engine]) })}\n`);
      const ms = Object.fromEntries(PHASES.map((k) => [k, { median: r2(median(samples.floor.map((s) => s[k]))), samples: samples.floor.map((s) => r2(s[k])) }]));
      const reads = { rows: plan.count, styles: plan.styles.length, style_props: plan.styles.reduce((n, s) => n + s[2].length, 0), boxes: plan.boxes.length,
        client_rects: plan.clientRects.length, text_rects: plan.textRects.length, scroll: plan.scroll.length, hits: plan.hits.length, unmapped: plan.unmapped };
      appendFileSync(OUT, `${JSON.stringify({ ...base, kind: 'floor', reps: samples.floor.length, snapshot_bytes: samples.floor[0].bytes, reads, ms })}\n`);
      const run = (e) => r2(median(samples[e].map((s) => s.runMs)));
      const [axe, gl, fl] = [run('axe-core'), run('glance'), ms.total.median];
      console.log(`${id.padEnd(15)} axe-core ${axe} ms  glance ${gl} ms  floor ${fl} ms (walk ${ms.walk.median}, boundary ${ms.boundary.median}, styles ${ms.styles.median}, layout ${ms.layout.median})  glance/floor ${r2(gl / fl)}  x-axe ${r2(axe / gl)}  load ${load.max}${base.valid ? '' : '  INVALID'}`);
      console.log(`${''.padEnd(15)} reads ${JSON.stringify(reads)}`);
    }
  } finally {
    await browser.close();
  }
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();

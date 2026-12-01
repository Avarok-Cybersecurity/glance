// Whole-run benchmark (docs/design/07-bench.md): glance against the reference axe-core 4.14.1
// (a black box: only its published `source` is injected) in the same Chromium, on every page in
// bench/pages.mjs, under each configuration in measure.mjs. Per cell the engines alternate on
// fresh pages: one warm-up each, then REPS samples; inject and run are timed separately. A cell
// whose 1-minute load rose above LOAD_MAX is measured again (07-bench.md 7.3).
//   GLANCE_HAR_DIR=<phase-0 HARs> GLANCE_MACHINE="<model>" node bench/whole/run.mjs [workload]...
// Appends one line per (workload, configuration, engine) to bench/results/whole-<date>.jsonl.
import { appendFileSync } from 'node:fs';
import { chromium } from 'playwright';
import { WORKLOADS } from '../pages.mjs';
import { ATTEMPTS, LOAD_MAX, REPS, SOURCES, load1, machineFields, outFile, quiet, requiredEnv } from './env.mjs';
import { CONFIGS, ENGINES, commonRules, enginesFor, sample, summarise } from './measure.mjs';
import { openWorkload } from './open.mjs';

const { harDir: HAR_DIR, model: MODEL } = requiredEnv();
const ids = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(WORKLOADS);
for (const id of ids) if (!(id in WORKLOADS)) throw new Error(`unknown workload ${id}`);

const browser = await chromium.launch();
const COMMON = await commonRules(browser, ENGINES.map((e) => SOURCES[e]));
const machine = machineFields(browser, MODEL);
const OUT = outFile('whole');

async function cell(id, config) {
  const engines = enginesFor(config);
  const samples = Object.fromEntries(engines.map((e) => [e, []]));
  const loads = [load1()];
  for (let rep = 0; rep <= REPS; rep++) {
    const order = rep % 2 ? [...engines].reverse() : engines;
    for (const engine of order) {
      const { context, page } = await openWorkload(browser, id, HAR_DIR);
      const s = await sample(page, SOURCES[engine], config, COMMON);
      await context.close();
      if (rep > 0) samples[engine].push(s);
      loads.push(load1());
    }
  }
  return { samples, loads };
}

try {
  for (const id of ids) for (const config of CONFIGS) {
    let result;
    for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
      await quiet();
      result = await cell(id, config);
      if (Math.max(...result.loads) <= LOAD_MAX) break;
      console.log(`${id} ${config}: load reached ${Math.max(...result.loads)}, attempt ${attempt} discarded`);
    }
    const { samples, loads } = result;
    const valid = Math.max(...loads) <= LOAD_MAX;
    for (const engine of enginesFor(config)) {
      const line = { date: new Date().toISOString(), workload: id, config, engine, ...summarise(samples[engine]),
        load1: { start: loads[0], end: loads[loads.length - 1], max: Math.max(...loads) }, valid, ...machine };
      appendFileSync(OUT, JSON.stringify(line) + '\n');
      console.log(`${id.padEnd(15)} ${config.padEnd(13)} ${engine.padEnd(9)} inject ${String(line.inject_ms.median).padStart(8)} ms  run ${String(line.run_ms.median).padStart(9)} ms  rules ${line.rules}  load ${line.load1.max}${valid ? '' : '  INVALID'}`);
    }
  }
} finally {
  await browser.close();
}

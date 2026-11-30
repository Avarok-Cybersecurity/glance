// Whole-run benchmark (docs/design/07-bench.md): glance against the reference axe-core 4.14.1
// (a black box: only its published `source` is injected) in the same Chromium, on every page in
// bench/pages.mjs, under each configuration in measure.mjs. Per cell the engines alternate on
// fresh pages: one warm-up each, then REPS samples; inject and run are timed separately. A cell
// whose 1-minute load rose above LOAD_MAX is measured again (07-bench.md 7.3).
//   GLANCE_HAR_DIR=<phase-0 HARs> GLANCE_MACHINE="<model>" node bench/whole/run.mjs [workload]...
// Appends one line per (workload, configuration, engine) to bench/results/whole-<date>.jsonl.
import { execFileSync } from 'node:child_process';
import { appendFileSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { WORKLOADS } from '../pages.mjs';
import { CONFIGS, ENGINES, commonRules, sample, summarise } from './measure.mjs';
import { openWorkload } from './open.mjs';

const REPS = 5;
const LOAD_MAX = 8;
const ATTEMPTS = 3;
const QUIET_WAIT_MS = 10 * 60 * 1000;
const ROOT = resolve(import.meta.dirname, '../..');
const require = createRequire(resolve(ROOT, 'package.json'));
const reference = require('axe-core');
const SOURCES = { 'axe-core': reference.source, glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8') };
const HAR_DIR = process.env.GLANCE_HAR_DIR;
const MODEL = process.env.GLANCE_MACHINE;
if (!HAR_DIR || !MODEL) throw new Error('set GLANCE_HAR_DIR (the phase-0 HAR recordings) and GLANCE_MACHINE (the machine model)');
const ids = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(WORKLOADS);
for (const id of ids) if (!(id in WORKLOADS)) throw new Error(`unknown workload ${id}`);

const browser = await chromium.launch();
const COMMON = await commonRules(browser, ENGINES.map((e) => SOURCES[e]));
const commit = execFileSync('git', ['rev-parse', '--short', 'HEAD'], { cwd: ROOT, encoding: 'utf8' }).trim();
const machine = {
  machine: MODEL, cpu: os.cpus()[0].model.trim(), cores: os.cpus().length, ram_gb: Math.round(os.totalmem() / 2 ** 30),
  os: `${os.platform()} ${os.release()}`, node: process.version, chromium: browser.version(),
  playwright: require('playwright/package.json').version, versions: { 'axe-core': reference.version, glance: `${JSON.parse(readFileSync(resolve(ROOT, 'package.json'), 'utf8')).version}+${commit}` },
};
const OUT = resolve(ROOT, `bench/results/whole-${new Date().toISOString().slice(0, 10)}.jsonl`);
const load1 = () => Math.round(os.loadavg()[0] * 100) / 100;

async function quiet() {
  const until = Date.now() + QUIET_WAIT_MS;
  while (load1() > LOAD_MAX) {
    if (Date.now() > until) throw new Error(`load stayed above ${LOAD_MAX} for ${QUIET_WAIT_MS / 60000} min`);
    await new Promise((r) => setTimeout(r, 15000));
  }
}

async function cell(id, config) {
  const samples = { 'axe-core': [], glance: [] };
  const loads = [load1()];
  for (let rep = 0; rep <= REPS; rep++) {
    const order = rep % 2 ? [...ENGINES].reverse() : ENGINES;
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
    for (const engine of ENGINES) {
      const line = { date: new Date().toISOString(), workload: id, config, engine, ...summarise(samples[engine]),
        load1: { start: loads[0], end: loads[loads.length - 1], max: Math.max(...loads) }, valid, ...machine };
      appendFileSync(OUT, JSON.stringify(line) + '\n');
      console.log(`${id.padEnd(15)} ${config.padEnd(13)} ${engine.padEnd(9)} inject ${String(line.inject_ms.median).padStart(8)} ms  run ${String(line.run_ms.median).padStart(9)} ms  rules ${line.rules}  load ${line.load1.max}${valid ? '' : '  INVALID'}`);
    }
  }
} finally {
  await browser.close();
}

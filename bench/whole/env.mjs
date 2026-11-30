// What every whole-page benchmark shares (docs/design/07-bench.md 7.3): the engines' sources, the
// load guard, and the machine and version fields each JSONL line carries.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import { resolve } from 'node:path';

export const REPS = 5;
export const LOAD_MAX = 8;
export const ATTEMPTS = 3;
const QUIET_WAIT_MS = 10 * 60 * 1000;
export const ROOT = resolve(import.meta.dirname, '../..');
export const require = createRequire(resolve(ROOT, 'package.json'));
const reference = require('axe-core');
export const SOURCES = { 'axe-core': reference.source, glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8') };

/** The phase-0 HAR directory and the machine model, both required. */
export function requiredEnv() {
  const harDir = process.env.GLANCE_HAR_DIR;
  const model = process.env.GLANCE_MACHINE;
  if (!harDir || !model) throw new Error('set GLANCE_HAR_DIR (the phase-0 HAR recordings) and GLANCE_MACHINE (the machine model)');
  return { harDir, model };
}

export const load1 = () => Math.round(os.loadavg()[0] * 100) / 100;

/** Waits until the 1-minute load is at or under LOAD_MAX; throws after ten minutes. */
export async function quiet() {
  const until = Date.now() + QUIET_WAIT_MS;
  while (load1() > LOAD_MAX) {
    if (Date.now() > until) throw new Error(`load stayed above ${LOAD_MAX} for ${QUIET_WAIT_MS / 60000} min`);
    await new Promise((r) => setTimeout(r, 15000));
  }
}

export const commit = () => execFileSync('git', ['rev-parse', '--short', 'HEAD'], { cwd: ROOT, encoding: 'utf8' }).trim();

export function machineFields(browser, model) {
  const version = JSON.parse(readFileSync(resolve(ROOT, 'package.json'), 'utf8')).version;
  return {
    machine: model, cpu: os.cpus()[0].model.trim(), cores: os.cpus().length, ram_gb: Math.round(os.totalmem() / 2 ** 30),
    os: `${os.platform()} ${os.release()}`, node: process.version, chromium: browser.version(),
    playwright: require('playwright/package.json').version, versions: { 'axe-core': reference.version, glance: `${version}+${commit()}` },
  };
}

export const outFile = (kind) => resolve(ROOT, `bench/results/${kind}-${new Date().toISOString().slice(0, 10)}.jsonl`);

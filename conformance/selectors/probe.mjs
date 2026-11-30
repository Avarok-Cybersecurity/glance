// Black-box selector probe: the same page under the reference (a probe rule reporting every
// element, configured on the reference side only) and under glance's selector generation (the
// dev-only select_probe example over the collector's snapshot). Compares target, ancestry,
// xpath and the absolutePaths target per element, keyed by a planted expando id. Both engines
// read the same page load: real pages generate ids at random, so a second load differs.
//
//   node conformance/selectors/probe.mjs --seeds 1-300 [--shape '{"maxDepth":3,"width":12,...}']
//        [--html <file>]... [--har <id>]...
//        [--out <report.json>] [--show <n>]
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { build } from 'esbuild';
import { chromium } from 'playwright';
import { page as genPage } from './gen.mjs';
import { buildTree, describe, plantIds, referenceTargets } from './inpage.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const REFERENCE = require('axe-core').source;
const HAR_DIR = process.env.GLANCE_HAR_DIR ?? resolve(ROOT, 'bench/phase0/har');

const args = process.argv.slice(2);
const opt = (name) => args.flatMap((a, i) => (args[i - 1] === name ? [a] : []));
const seedArg = opt('--seeds')[0];
const seeds = [];
if (seedArg) {
  const [a, b] = seedArg.split('-').map(Number);
  for (let s = a; s <= (b ?? a); s++) seeds.push(s);
}
const show = Number(opt('--show')[0] ?? 30);
const shapeArg = opt('--shape')[0];
const shape = shapeArg === undefined ? undefined : JSON.parse(shapeArg);

const probeBundle = (await build({
  entryPoints: [resolve(ROOT, 'js/dev/select-probe-entry.ts')],
  bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
})).outputFiles[0].text;

const SHELL = '<!doctype html><html lang="en"><head><title>t</title></head><body></body></html>';
const sources = [
  ...seeds.map((s) => ({ name: `seed-${s}`, tree: genPage(s, shape) })),
  ...opt('--html').map((f) => ({ name: f, html: readFileSync(resolve(f), 'utf8') })),
  ...opt('--har').map((id) => ({ name: `har-${id}`, har: id })),
];
const { PAGES } = await import(resolve(ROOT, 'bench/phase0/pages.mjs'));

const browser = await chromium.launch();

async function open(src) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  if (src.har) {
    await context.routeFromHAR(resolve(HAR_DIR, `${src.har}.har`), { notFound: 'abort' });
  } else {
    await context.route('**/*', (route) => route.abort());
  }
  const page = await context.newPage();
  if (src.har) {
    await page.goto(PAGES.find((p) => p.id === src.har).url, { waitUntil: 'load' });
    // Real pages keep inserting nodes after load (Wikipedia's head scripts); let them settle.
    await page.waitForTimeout(1500);
  } else {
    await page.setContent(src.html ?? SHELL);
    if (src.tree) await page.evaluate(buildTree, src.tree);
  }
  await page.evaluate(plantIds);
  return { context, page };
}

execFileSync('cargo', ['build', '-q', '--release', '-p', 'glance-a11y', '--example', 'select_probe'], {
  cwd: ROOT, stdio: 'inherit', env: { ...process.env, CARGO_BUILD_JOBS: '4' },
});
const PROBE_BIN = resolve(process.env.CARGO_TARGET_DIR ?? resolve(ROOT, 'target'), 'release/examples/select_probe');
// GLANCE_PROBE_DUMP=<dir> keeps each page's input, to profile the binary on it.
const glanceSelectors = (snapshot, name) => {
  const input = JSON.stringify([snapshot]);
  if (process.env.GLANCE_PROBE_DUMP) writeFileSync(resolve(process.env.GLANCE_PROBE_DUMP, `${name}.json`), input);
  return JSON.parse(execFileSync(PROBE_BIN, { input, maxBuffer: 1 << 30 }).toString())[0];
};

const FIELDS = ['target', 'ancestry', 'xpath', 'absolute'];
const totals = Object.fromEntries(FIELDS.map((f) => [f, { agree: 0, total: 0 }]));
const report = [];
let missing = 0;
let timing = { elements: 0, ms: 0 };
for (const src of sources) {
  const g = await open(src);
  await g.page.evaluate(REFERENCE);
  const ref = await g.page.evaluate(referenceTargets);
  await g.page.evaluate(probeBundle);
  const ours = glanceSelectors(await g.page.evaluate(() => window.__glanceSelectProbe()), src.name);
  timing = { elements: timing.elements + ours.elements, ms: timing.ms + ours.targetMs };
  const bad = [];
  for (const [pid, r] of Object.entries(ref)) {
    const o = ours.nodes[pid];
    if (!o) { missing++; continue; }
    for (const f of FIELDS) {
      totals[f].total++;
      if (JSON.stringify(r[f]) === JSON.stringify(o[f])) totals[f].agree++;
      else bad.push({ pid, field: f, reference: r[f], glance: o[f] });
    }
  }
  for (const pid of new Set(bad.map((b) => Number(b.pid)))) {
    const element = await g.page.evaluate(describe, pid);
    for (const b of bad.filter((x) => Number(x.pid) === pid)) report.push({ page: src.name, ...b, element });
  }
  if (src.har) console.log(`${src.name}: ${ours.elements} elements, targets in ${ours.targetMs.toFixed(1)} ms (index ${ours.indexMs.toFixed(1)} ms)`);
  await g.context.close();
}
await browser.close();

for (const b of report.slice(0, show)) {
  console.log(`${b.page} #${b.pid} ${b.field} ${b.element}\n  ref:    ${JSON.stringify(b.reference)}\n  glance: ${JSON.stringify(b.glance)}`);
}
for (const f of FIELDS) {
  const { agree, total } = totals[f];
  console.log(`${f.padEnd(9)} ${agree}/${total} (${((100 * agree) / Math.max(1, total)).toFixed(2)}%)`);
}
console.log(`pages ${sources.length}, reference nodes without a glance row ${missing}`);
console.log(`target generation: ${((1000 * timing.ms) / Math.max(1, timing.elements)).toFixed(2)} ms per 1,000 targets`);
const out = opt('--out')[0];
if (out) writeFileSync(resolve(out), `${JSON.stringify(report, null, 1)}\n`);
const failed = report.length > 0 || missing > 0;
process.exit(failed ? 1 : 0);

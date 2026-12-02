// The in-browser comparison the site's live demo is gated on (docs/design/09-live-demo.md 9.1).
// It serves exactly what the demo add-on serves, under the site's own CSP, and drives the demo's
// own harness (demo/harness.mjs) in Chromium: each engine in a fresh iframe, one at a time, in
// random order; a cold load and first run, then warm rounds. Every iteration uses a new browser
// context, so each cold load is a real fetch. Writes bench/browser/results/chromium.jsonl.
//   npm run build && node bench/browser/run.mjs [iterations]   (default 9; at least 7)
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import os from 'node:os';
import { extname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright';
import addon, { sri } from '../../demo/addon.mjs';
import { headersFile } from '../../site/lib/headers.mjs';

const WARM_RUNS = 7;
const iterations = Number(process.argv[2] ?? 9);
if (!Number.isInteger(iterations) || iterations < 7) throw new Error('bench/browser/run.mjs: iterations must be an integer of at least 7');

const root = resolve(import.meta.dirname, '../..');
const toml = await import(pathToFileURL(createRequire(join(root, 'site/package.json')).resolve('smol-toml')).href);
const refresh = toml.parse(readFileSync(join(root, 'refresh.toml'), 'utf8'));
const pkg = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const demo = await addon({ root, refresh, pkg });
const config = JSON.parse(readFileSync(join(root, demo.files['demo/config.json']), 'utf8'));
const engines = ['axe', 'glance'].map((id) => {
  const src = `demo/${id === 'axe' ? 'axe' : 'glance'}.min.js`;
  return { id, src: `/${src}`, integrity: sri('sha384', readFileSync(join(root, demo.files[src]))) };
});

// The CSP line the site sends, for the demo's own flags (the style hash is irrelevant here: the
// host page has no stylesheet, and the sample pages' CSS is constructed, which CSP does not cover).
const csp = headersFile({ styleHash: 'none', scriptHashes: [], csp: demo.csp, cached: [] })
  .split('\n').find((l) => l.trim().startsWith('Content-Security-Policy:')).split(': ').slice(1).join(': ');
const TYPES = { '.mjs': 'text/javascript', '.js': 'text/javascript', '.json': 'application/json' };
const HOST = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>glance browser bench</title></head><body><div id="axe"></div><div id="glance"></div></body></html>';

const server = createServer((req, res) => {
  const path = new URL(req.url, 'http://x').pathname;
  const file = path === '/' ? undefined : demo.files[path.slice(1)];
  if (path !== '/' && file === undefined) return void res.writeHead(404).end();
  res.writeHead(200, {
    'Content-Security-Policy': csp, 'X-Content-Type-Options': 'nosniff', 'Cache-Control': 'no-cache',
    'Content-Type': file === undefined ? 'text/html; charset=utf-8' : TYPES[extname(file)],
  });
  res.end(file === undefined ? HOST : readFileSync(join(root, file)));
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const origin = `http://127.0.0.1:${server.address().port}`;

// Runs in the page: the demo harness's comparison, reduced to plain records.
async function measure({ setup, pageId, warmRuns }) {
  const h = await import('/demo/harness.mjs');
  const records = [];
  const frameFor = (engine) => ({ container: document.getElementById(engine.id), title: `${engine.id} sample` });
  for await (const e of h.compare({ setup, page: setup.pages[pageId], frameFor, warmRuns })) {
    if (e.type === 'load') records.push({ engine: e.engine, phase: 'cold-load', ms: e.ms, bytes: e.bytes });
    else if (e.type === 'first') records.push({ engine: e.engine, phase: 'cold-first', ms: e.ms, violations: e.summary.violations, passes: e.summary.passes, incomplete: e.summary.incomplete });
    else if (e.type === 'warm') records.push({ engine: e.engine, phase: 'warm', round: e.round, ms: e.ms });
    else return { records, elements: e.elements, differences: e.differences };
  }
  throw new Error('the comparison ended without a result');
}

const browser = await chromium.launch();
const machine = {
  cpu: os.cpus()[0].model.trim(), cores: os.cpus().length, os: `${os.platform()} ${os.release()}`,
  node: process.version, chromium: browser.version(), date: new Date().toISOString().slice(0, 10),
};
const shuffle = (xs) => xs.map((x) => [Math.random(), x]).sort((a, b) => a[0] - b[0]).map(([, x]) => x);
const lines = [];
const differences = new Map();
try {
  for (let iteration = 1; iteration <= iterations; iteration++) {
    const context = await browser.newContext();
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await page.goto(origin);
    for (const pageId of shuffle(Object.keys(config.pages))) {
      const setup = { engines, rules: config.rules, pages: config.pages };
      const result = await page.evaluate(measure, { setup, pageId, warmRuns: WARM_RUNS });
      if (result.differences.length > 0) differences.set(pageId, result.differences);
      const load = os.loadavg()[0];
      for (const r of result.records) {
        lines.push({
          ...r, engine: r.engine === 'axe' ? 'axe-core' : 'glance', page: pageId, iteration, elements: result.elements,
          rules: config.rules.length, equivalent: result.differences.length === 0, load1: Math.round(load * 100) / 100, ...machine,
        });
      }
    }
    if (errors.length > 0) throw new Error(`page errors: ${errors.join('; ')}`);
    await context.close();
    process.stdout.write(`iteration ${iteration}/${iterations}\n`);
  }
} finally {
  await browser.close();
  server.close();
}

mkdirSync(join(root, 'bench/browser/results'), { recursive: true });
writeFileSync(join(root, 'bench/browser/results/chromium.jsonl'), lines.map((l) => JSON.stringify(l)).join('\n') + '\n');
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
for (const pageId of Object.keys(config.pages)) {
  for (const phase of ['cold-load', 'cold-first', 'warm']) {
    const cell = (engine) => median(lines.filter((l) => l.page === pageId && l.phase === phase && l.engine === engine).map((l) => l.ms)).toFixed(1);
    console.log(`${pageId.padEnd(6)} ${phase.padEnd(10)} axe-core ${cell('axe-core').padStart(8)} ms   glance ${cell('glance').padStart(8)} ms`);
  }
}
for (const [pageId, diff] of differences) console.log(`${pageId}: engines differ: ${diff.join('; ')}`);

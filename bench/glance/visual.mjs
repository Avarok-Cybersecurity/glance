// target-size and link-in-text-block, each rule alone, on the phase-0 HAR pages: glance
// against the reference (injected as a black box, as bench/phase0 does), fresh page load per
// sample, one warmup then the median of REPS. One JSONL line per (page, rule, engine).
//   node bench/glance/visual.mjs <har dir> <out.jsonl> [rule...]   (after npm run build)
import { appendFileSync, readFileSync } from 'node:fs';
import { cpus, loadavg } from 'node:os';
import { resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import axe from 'axe-core';
import { chromium } from 'playwright';
import { PAGES } from '../phase0/pages.mjs';

const [harDir, out, ...ruleArgs] = process.argv.slice(2);
if (!harDir || !out) throw new Error('usage: visual.mjs <har dir> <out.jsonl> [rule...]');
const RULES = ruleArgs.length ? ruleArgs : ['target-size', 'link-in-text-block'];
const REPS = Number(process.env.REPS ?? 5);
const ENGINES = {
  reference: axe.source,
  glance: readFileSync(resolve(import.meta.dirname, '../../dist/glance.min.js'), 'utf8'),
};
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const machine = execFileSync('sysctl', ['-n', 'hw.model']).toString().trim();

const browser = await chromium.launch();
for (const { id, url } of PAGES) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  await context.routeFromHAR(resolve(harDir, `${id}.har`), { notFound: 'abort' });
  const page = await context.newPage();
  for (const rule of RULES) {
    for (const [engine, source] of Object.entries(ENGINES)) {
      const runs = [];
      let counts, elements;
      for (let i = 0; i < REPS + 1; i++) {
        await page.goto(url, { waitUntil: 'load' });
        await page.waitForTimeout(500);
        await page.evaluate(source);
        const r = await page.evaluate(async (ruleId) => {
          const t = performance.now();
          const res = await window.axe.run(document, { runOnly: { type: 'rule', values: [ruleId] } });
          const ms = performance.now() - t;
          const n = (g) => g.reduce((a, x) => a + x.nodes.length, 0);
          return { ms, counts: { violations: n(res.violations), passes: n(res.passes), incomplete: n(res.incomplete) },
            elements: document.getElementsByTagName('*').length };
        }, rule);
        if (i === 0) continue;
        runs.push(r.ms); counts = r.counts; elements = r.elements;
      }
      const line = { date: new Date().toISOString(), page: id, rule, engine, runMs: Math.round(median(runs) * 100) / 100,
        samples: runs.map((x) => Math.round(x * 100) / 100), counts, elements, load1: loadavg()[0], machine, cores: cpus().length };
      appendFileSync(out, `${JSON.stringify(line)}\n`);
      console.log(`${id} ${rule} ${engine}: ${line.runMs} ms (load ${line.load1.toFixed(1)})`);
    }
  }
  await context.close();
}
await browser.close();

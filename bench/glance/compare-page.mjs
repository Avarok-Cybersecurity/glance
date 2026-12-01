// Results of one rule on one phase-0 HAR page under both engines, node by node: which nodes
// land in different groups, with each side's check data (results objects only).
//   node bench/glance/compare-page.mjs <har dir> <page id> <rule> [limit]
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import axe from 'axe-core';
import { chromium } from 'playwright';
import { PAGES } from '../phase0/pages.mjs';

const [harDir, id, rule, limit = '15'] = process.argv.slice(2);
const { url } = PAGES.find((p) => p.id === id);
const GLANCE = readFileSync(resolve(import.meta.dirname, '../../dist/glance.min.js'), 'utf8');
const browser = await chromium.launch();
const results = {};
for (const [engine, source] of [['reference', axe.source], ['glance', GLANCE]]) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  await context.routeFromHAR(resolve(harDir, `${id}.har`), { notFound: 'abort' });
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(500);
  await page.evaluate(source);
  results[engine] = await page.evaluate(async (r) => {
    const res = await window.axe.run(document, { runOnly: { type: 'rule', values: [r] } });
    const out = {};
    for (const g of ['violations', 'passes', 'incomplete']) {
      for (const x of res[g]) for (const n of x.nodes) {
        out[n.html.replace(/\s+/g, " ").replace(/uid_[a-z0-9]+|lit\$[0-9]+\$|label-[a-z0-9]+/g, "*").slice(0, 150)] = { g, checks: [...n.any, ...n.all, ...n.none].map((c) => `${c.id} ${JSON.stringify(c.data)}`) };
      }
    }
    return out;
  }, rule);
  await context.close();
}
await browser.close();
const keys = new Set([...Object.keys(results.reference), ...Object.keys(results.glance)]);
let shown = 0;
for (const k of keys) {
  const a = results.reference[k], b = results.glance[k];
  if (a?.g === b?.g) continue;
  if (shown++ >= Number(limit)) continue;
  console.log(`${k}\n  reference: ${a ? `${a.g} ${a.checks.join(' | ')}` : '-'}\n  glance:    ${b ? `${b.g} ${b.checks.join(' | ')}` : '-'}`);
}
console.log(`${shown} nodes differ in group`);

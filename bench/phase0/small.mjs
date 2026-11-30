// Small-page check: a generated ~300-element app-like page, axe.run with Citadel tags vs walk.
import { chromium } from 'playwright';
import axe from 'axe-core';
import { appendFileSync } from 'node:fs';
import { smallPage } from '../pages.mjs';
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const html = smallPage();
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const b = await chromium.launch(); const p = await b.newPage();
const inject = [], run = [];
for (let i = 0; i < 6; i++) {
  await p.setContent(html);
  let t = Date.now(); await p.evaluate(axe.source); const inj = Date.now() - t;
  const ms = await p.evaluate(async (t) => { const s = performance.now(); await axe.run(document, { runOnly: { type: 'tag', values: t } }); return performance.now() - s; }, TAGS);
  if (i) { inject.push(inj); run.push(ms); }
}
const elements = await p.evaluate(() => document.getElementsByTagName('*').length);
const row = { page: 'synthetic-small', elements, injectMs: median(inject), axeTagsMs: median(run), samples: { inject, run } };
appendFileSync('results/phase0.jsonl', JSON.stringify(row) + '\n'); console.log(JSON.stringify(row));
await b.close();

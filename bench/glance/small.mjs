// glance on the phase-0 small page (bench/pages.mjs smallPage);
// it injects dist/glance.min.js with page.evaluate(source) and times inject and axe.run.
//   node bench/glance/small.mjs   (after npm run build)
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { smallPage } from '../pages.mjs';

const SOURCE = readFileSync(resolve(import.meta.dirname, '../../dist/glance.min.js'), 'utf8');
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const html = smallPage();
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };

const b = await chromium.launch();
const p = await b.newPage();
const inject = [], first = [], warm = [], tagRun = [];
for (let i = 0; i < 6; i++) {
  await p.setContent(html);
  const t = performance.now();
  await p.evaluate(SOURCE);
  const inj = performance.now() - t;
  const ms = await p.evaluate(async (tags) => {
    const time = async (o) => { const s = performance.now(); await window.axe.run(document, o); return performance.now() - s; };
    return [await time({}), await time({}), await time({ runOnly: { type: 'tag', values: tags } })];
  }, TAGS);
  if (i) { inject.push(inj); first.push(ms[0]); warm.push(ms[1]); tagRun.push(ms[2]); }
}
const elements = await p.evaluate(() => document.getElementsByTagName('*').length);
const r = (x) => Math.round(x * 100) / 100;
console.log(JSON.stringify({
  page: 'synthetic-small', elements, sourceBytes: Buffer.byteLength(SOURCE),
  injectMs: r(median(inject)), firstRunMs: r(median(first)), warmRunMs: r(median(warm)), tagRunMs: r(median(tagRun)),
}));
await b.close();

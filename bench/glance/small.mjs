// glance on the phase-0 small page: the page generator is copied from bench/phase0/small.mjs;
// it injects dist/glance.min.js with page.evaluate(source) and times inject and axe.run.
//   node bench/glance/small.mjs   (after npm run build)
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';

const SOURCE = readFileSync(resolve(import.meta.dirname, '../../dist/glance.min.js'), 'utf8');
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const item = (i) => `<li><a href="#r${i}">Room ${i}</a> <button aria-label="Mute ${i}">x</button><span style="color:#777">note ${i}</span></li>`;
const html = `<!doctype html><html lang="en"><head><title>t</title></head><body><header><nav><ul>${Array.from({ length: 40 }, (_, i) => item(i)).join('')}</ul></nav></header><main><h1>Chat</h1><form><label for=m>Message</label><input id=m><button>Send</button></form>${Array.from({ length: 40 }, (_, i) => `<p>Message <strong>${i}</strong> <a href="#">link</a></p>`).join('')}</main></body></html>`;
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

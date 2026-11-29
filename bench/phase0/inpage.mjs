// In-page lower bound for a drop-in `source` build: one walk over every element reading the
// same computed styles and a bounding rect, with no rule logic. Median of REPS after a warmup.
import { chromium } from 'playwright';
import { appendFileSync } from 'node:fs';
import { PAGES } from './pages.mjs';

const REPS = Number(process.env.REPS ?? 5);
const PROPS = ['display', 'visibility', 'opacity', 'color', 'background-color', 'background-image',
  'font-size', 'font-weight', 'position', 'z-index', 'overflow', 'clip', 'clip-path', 'transform',
  'text-indent', 'line-height', 'letter-spacing', 'word-spacing', 'pointer-events', 'mix-blend-mode',
  'filter', 'text-shadow', 'content', 'width', 'height', 'outline-style', 'border-top-color'];
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };

const browser = await chromium.launch();
for (const { id, url } of PAGES) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  await context.routeFromHAR(`har/${id}.har`, { notFound: 'abort' });
  const page = await context.newPage();
  const walk = [], walkText = [];
  for (let i = 0; i < REPS + 1; i++) {
    await page.goto(url, { waitUntil: 'load' });
    await page.waitForTimeout(500);
    const r = await page.evaluate((props) => {
      const t0 = performance.now();
      const all = document.getElementsByTagName('*');
      const cols = props.map(() => new Array(all.length));
      const rects = new Float64Array(all.length * 4);
      for (let k = 0; k < all.length; k++) {
        const cs = getComputedStyle(all[k]);
        for (let p = 0; p < props.length; p++) cols[p][k] = cs.getPropertyValue(props[p]);
        const b = all[k].getBoundingClientRect();
        rects[k * 4] = b.x; rects[k * 4 + 1] = b.y; rects[k * 4 + 2] = b.width; rects[k * 4 + 3] = b.height;
      }
      const t1 = performance.now();
      const tw = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      const range = document.createRange(); let n = 0;
      while (tw.nextNode()) { range.selectNodeContents(tw.currentNode); n += range.getClientRects().length; }
      return { walkMs: t1 - t0, textRectsMs: performance.now() - t1, n };
    }, PROPS);
    if (i === 0) continue;
    walk.push(r.walkMs); walkText.push(r.textRectsMs);
  }
  const row = { page: id, kind: 'inpage-walk', reps: REPS, walkMs: median(walk), textRectsMs: median(walkText), samples: { walk, walkText } };
  appendFileSync('results/phase0.jsonl', JSON.stringify(row) + '\n');
  console.log(JSON.stringify({ ...row, samples: undefined }));
  await context.close();
}
await browser.close();

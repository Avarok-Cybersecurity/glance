// Phase 0 black-box profile of axe-core: wall time of axe.run (Citadel tags and all rules),
// per-rule time from axe's own performanceTimer, fixed overhead (one trivial rule), and the
// time to take a CDP DOMSnapshot of the same page. Replays recorded HARs; network is blocked.
import { chromium } from 'playwright';
import axe from 'axe-core';
import { writeFileSync, appendFileSync } from 'node:fs';
import { PAGES } from './pages.mjs';

const REPS = Number(process.env.REPS ?? 5);
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const STYLES = ['display', 'visibility', 'opacity', 'color', 'background-color', 'background-image',
  'font-size', 'font-weight', 'position', 'z-index', 'overflow', 'clip', 'clip-path', 'transform',
  'text-indent', 'line-height', 'letter-spacing', 'word-spacing', 'pointer-events', 'mix-blend-mode',
  'filter', 'text-shadow', 'content', 'width', 'height', 'outline-style', 'border-top-color'];
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const OUT = 'results/phase0.jsonl';

const browser = await chromium.launch();
for (const { id } of PAGES) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  await context.routeFromHAR(`har/${id}.har`, { notFound: 'abort' });
  const page = await context.newPage();
  const logs = [];
  page.on('console', (m) => logs.push(m.text()));
  const load = async () => {
    await page.goto(PAGES.find((p) => p.id === id).url, { waitUntil: 'load' });
    await page.waitForTimeout(500);
    await page.evaluate(axe.source);
  };
  const timeRun = (opts) => page.evaluate(async (o) => {
    const t = performance.now();
    const r = await window.axe.run(document, o);
    return { ms: performance.now() - t, violations: r.violations.length,
      passes: r.passes.length, incomplete: r.incomplete.length, inapplicable: r.inapplicable.length };
  }, opts);
  const cdp = await context.newCDPSession(page);
  const row = { page: id, reps: REPS };
  const snap = [], tagsRun = [], allRun = [], fixed = [];
  for (let i = 0; i < REPS + 1; i++) {
    await load();
    if (i === 0) row.elements = await page.evaluate(() => document.getElementsByTagName('*').length);
    let t = performance.now();
    const s = await cdp.send('DOMSnapshot.captureSnapshot',
      { computedStyles: STYLES, includeDOMRects: true, includePaintOrder: true });
    const snapMs = performance.now() - t;
    const runT = await timeRun({ runOnly: { type: 'tag', values: TAGS } });
    await load();
    const runA = await timeRun({});
    await load();
    const runF = await timeRun({ runOnly: { type: 'rule', values: ['html-has-lang'] } });
    if (i === 0) { row.snapshotNodes = s.documents.reduce((n, d) => n + d.nodes.nodeType.length, 0);
      row.tagsResult = runT; row.allResult = runA; continue; } // warmup
    snap.push(snapMs); tagsRun.push(runT.ms); allRun.push(runA.ms); fixed.push(runF.ms);
  }
  Object.assign(row, { snapshotMs: median(snap), axeTagsMs: median(tagsRun), axeAllMs: median(allRun),
    axeOneTrivialRuleMs: median(fixed), samples: { snap, tagsRun, allRun, fixed } });
  await load();
  logs.length = 0;
  await page.evaluate((t) => window.axe.run(document, { performanceTimer: true, runOnly: { type: 'tag', values: t } }), TAGS);
  writeFileSync(`results/${id}.perftimer.log`, logs.join('\n'));
  appendFileSync(OUT, JSON.stringify(row) + '\n');
  console.log(JSON.stringify({ ...row, samples: undefined }));
  await context.close();
}
await browser.close();

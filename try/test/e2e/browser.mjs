// What the browser end-to-end tests share: opening the home page, auditing it with both engines
// (axe-core as a black box) and where screenshots go.
import { readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { ROOT } from './harness.mjs';

// Where screenshots go: TRY_SHOTS_DIR (CI uploads it), else the OS temp directory, because a
// screenshot is evidence for a reviewer, not a test input.
export const SHOTS = process.env.TRY_SHOTS_DIR ?? join(tmpdir(), 'try-now-shots');
const ENGINES = { glance: 'site/dist/demo/glance.min.js', 'axe-core': 'site/dist/demo/axe.min.js' };

/** The home page at `width`, scrolled to Try now; page errors and requested paths are collected. */
export async function openTry(browser, origin, width, requested) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: 'light' });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('request', (r) => requested.push(new URL(r.url()).pathname));
  // WebKit applies upgrade-insecure-requests to loopback too, and the harness serves plain http.
  if (browser.browserType().name() === 'webkit') {
    await page.route((url) => url.origin === origin, async (route) => {
      if (route.request().resourceType() !== 'document') return route.fallback();
      const response = await route.fetch();
      const headers = response.headers();
      headers['content-security-policy'] = headers['content-security-policy'].replace('upgrade-insecure-requests', '');
      return route.fulfill({ response, headers });
    });
  }
  await page.goto(`${origin}/#try`, { waitUntil: 'load' });
  return { page, errors };
}

/** Violations glance and axe-core find on the page as it is now (frames excepted). */
export async function audit(page) {
  const found = {};
  for (const [name, file] of Object.entries(ENGINES)) {
    await page.evaluate(readFileSync(join(ROOT, file), 'utf8'));
    found[name] = await page.evaluate(async () => {
      const r = await window.axe.run(document, { iframes: false });
      return r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
    });
  }
  return found;
}

/** Every displayed caption, header and data cell (box and content) that does not lie within both the
 *  viewport and the table region's visible box, plus how far the region scrolls sideways. */
export const misfits = (page) => page.evaluate(() => {
  const vw = document.documentElement.clientWidth;
  const region = document.querySelector('.try-wrap').getBoundingClientRect();
  const lo = Math.max(0, region.left) - 0.5;
  const hi = Math.min(vw, region.right) + 0.5;
  const fits = (r) => r.width === 0 || (r.left >= lo && r.right <= hi);
  const bad = [];
  for (const cell of document.querySelectorAll('#try-table caption, #try-table th, #try-table td')) {
    if (cell.getClientRects().length === 0) continue; // not displayed in this layout
    // What is drawn: text (screen-reader-only text excepted, clipped to nothing by design) and images.
    const shown = [];
    const walk = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    for (let n = walk.nextNode(); n !== null; n = walk.nextNode()) {
      if (n instanceof HTMLImageElement) shown.push(n.getBoundingClientRect());
      else if (n.nodeType === Node.TEXT_NODE && n.textContent.trim() !== '' && n.parentElement.closest('.sr') === null) {
        const text = document.createRange();
        text.selectNodeContents(n);
        shown.push(...text.getClientRects());
      }
    }
    if (!fits(cell.getBoundingClientRect()) || !shown.every(fits)) bad.push(`${cell.tagName.toLowerCase()}: ${cell.textContent.trim().slice(0, 40)}`);
  }
  const wrap = document.querySelector('.try-wrap');
  return { bad, sideways: wrap.scrollWidth - wrap.clientWidth };
});

// Try now in Chromium, on the built site and the production Worker (harness.mjs): nothing loads
// before the form is used; a single page is rendered, checked in the page by glance and scored;
// a crawl (Turnstile test keys) scans the fixture site breadth first within its cap and skips
// what robots.txt disallows; the table sorts by keyboard; thumbnails load with alt text; and with
// results showing, glance and axe-core (run as a black box) find no violation on the page.
//   node site/build.mjs && node --test try/test/e2e/ui.test.mjs
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { ROOT, startTryNow } from './harness.mjs';

// Where the 390 px and 1280 px screenshots go: TRY_SHOTS_DIR (CI uploads it), else the OS temp
// directory, because a screenshot is evidence for a reviewer, not a test input.
const SHOTS = process.env.TRY_SHOTS_DIR ?? join(tmpdir(), 'try-now-shots');
const ENGINES = { glance: 'site/dist/demo/glance.min.js', 'axe-core': 'site/dist/demo/axe.min.js' };
// Generous: wrangler's local Chrome renders each page, then glance checks it in the page.
const SCAN_MS = 120_000;

let tn;
let browser;
const requested = [];

before(async () => {
  mkdirSync(SHOTS, { recursive: true });
  tn = await startTryNow({ turnstile: true, monthlySeconds: 36_000 });
  browser = await chromium.launch();
});
after(async () => {
  await browser?.close();
  await tn?.dispose();
});

async function open(width) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: 'light' });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('request', (r) => requested.push(new URL(r.url()).pathname));
  await page.goto(`${tn.origin}/#try`, { waitUntil: 'load' });
  return { page, errors };
}

const rows = (page) => page.locator('#try-table tbody tr');

async function audit(page) {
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

test('nothing of Try now loads before the form is used', async () => {
  const from = requested.length;
  const { page, errors } = await open(1280);
  await page.waitForTimeout(1500);
  const fetched = requested.slice(from).filter((p) => p.startsWith('/try/') || p.endsWith('glance.min.js'));
  assert.deepEqual(fetched, []);
  assert.equal(await page.locator('iframe').count(), 0);
  assert.ok(await page.locator('#try-url').isVisible());
  assert.deepEqual(errors, []);
  await page.context().close();
});

test('one page: rendered in the cloud browser, checked here, scored, with a thumbnail', async () => {
  const { page, errors } = await open(1280);
  await page.fill('#try-url', 'shop.example');
  await page.press('#try-url', 'Enter');
  await rows(page).first().waitFor({ timeout: SCAN_MS });
  await page.waitForFunction(() => /Scanned 1 page/.test(document.getElementById('try-status').textContent));
  assert.equal(await rows(page).count(), 1);
  const score = Number(await rows(page).first().locator('.try-score').textContent());
  assert.ok(score > 0 && score < 100, `score ${score}`);
  // The fixture has a button without a name, rendered by its script: proof the page's script ran in the cloud browser.
  assert.match(await page.locator('#try-details').textContent(), /button-name/);
  assert.match(await page.locator('#try-details').textContent(), /color-contrast/);
  const thumb = rows(page).first().locator('img.try-thumb');
  assert.equal(await thumb.getAttribute('alt'), 'Thumbnail of Fixture Shop (https://shop.example/)');
  await thumb.scrollIntoViewIfNeeded();
  await page.waitForFunction((el) => el.complete && el.naturalWidth > 0, await thumb.elementHandle());
  assert.equal(await page.locator('#try-frames iframe').count(), 0, 'the scan frame is removed once it answers');
  assert.match(await page.locator('#try-summary').textContent(), /^Site score \d+: the mean of 1 page score\.$/);
  assert.deepEqual(errors, []);
  await page.context().close();
});

test('a crawl: bot check, breadth first within the cap, robots.txt honoured; sorting; no violations', async () => {
  const { page, errors } = await open(1280);
  await page.fill('#try-url', 'https://shop.example/');
  await page.check('#try-crawl');
  await page.waitForFunction(() => /Bot check passed/.test(document.getElementById('try-crawl-note').textContent), null, { timeout: 60_000 });
  await page.fill('#try-pages', '5');
  await page.click('#try-start');
  // The run is over when Scan is enabled again; a failure then shows as the status line's message.
  await page.waitForFunction(() => document.getElementById('try-start').disabled, null, { timeout: 10_000 });
  await page.waitForFunction(() => !document.getElementById('try-start').disabled, null, { timeout: SCAN_MS * 3 });
  const status = await page.locator('#try-status').textContent();
  assert.match(status, /Crawl finished/);
  assert.match(status, /5 pages scanned/);
  assert.match(status, /skipped for robots\.txt/);
  const urls = await page.locator('#try-table tbody .try-url').allTextContents();
  assert.equal(urls.length, 5);
  assert.equal(urls[0], 'https://shop.example/', 'the start page is scanned first');
  assert.ok(!urls.some((u) => u.includes('/private/')), 'robots.txt disallows /private/');
  assert.ok(urls.every((u) => u.startsWith('https://shop.example/')), 'same origin only');
  // The first level (the start page's links) is scanned before the second.
  assert.deepEqual(new Set(urls.slice(1, 4)), new Set(['https://shop.example/about.html', 'https://shop.example/products/', 'https://shop.example/contact.html']));

  const header = page.locator('th[data-key="score"]');
  await header.locator('button').focus();
  await page.keyboard.press('Enter');
  assert.equal(await header.getAttribute('aria-sort'), 'descending');
  const scores = (await page.locator('#try-table tbody .try-score').allTextContents()).map(Number);
  assert.deepEqual(scores, [...scores].sort((a, b) => b - a));
  await page.keyboard.press('Space');
  assert.equal(await header.getAttribute('aria-sort'), 'ascending');
  assert.equal(await page.locator('th[aria-sort]').count(), 1);

  const found = await audit(page);
  assert.deepEqual(found, { glance: [], 'axe-core': [] });
  await page.locator('#try').screenshot({ path: join(SHOTS, 'try-now-1280.png') });
  assert.deepEqual(errors, []);
  await page.context().close();
});

test('390 px: the section and its results fit the phone layout, with no violations', async () => {
  const { page, errors } = await open(390);
  await page.fill('#try-url', 'https://shop.example/about.html');
  await page.click('#try-start');
  await rows(page).first().waitFor({ timeout: SCAN_MS });
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(overflow, 0, 'the page does not scroll sideways; only the table region does');
  assert.deepEqual(await audit(page), { glance: [], 'axe-core': [] });
  await page.locator('#try').screenshot({ path: join(SHOTS, 'try-now-390.png') });
  assert.deepEqual(errors, []);
  await page.context().close();
});

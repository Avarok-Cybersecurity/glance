// The live comparison in Chromium, on the built site under its own CSP: nothing loads before the
// click; the dialog fills with live numbers; Esc closes it and focus returns to the button; and,
// with the dialog open, both engines find no violation on the page (sample frames excluded: they
// are deliberately imperfect pages).
//   npm run build && node site/build.mjs && node --test demo/test/browser/*.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { serve } from './serve.mjs';

const root = resolve(import.meta.dirname, '../../..');
const dist = resolve(root, 'site/dist');
const ENGINES = { 'axe-core': 'site/dist/demo/axe.min.js', glance: 'site/dist/demo/glance.min.js' };
let site;
let browser;

before(async () => {
  site = await serve(dist);
  browser = await chromium.launch();
});
after(async () => {
  await browser?.close();
  await site?.close();
});

async function openHome(theme) {
  const context = await browser.newContext({ colorScheme: theme });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto(`${site.origin}/`, { waitUntil: 'load' });
  return { page, errors };
}

async function runComparison(page) {
  await page.click('#live-open');
  await page.waitForFunction(() => document.getElementById('live-dialog').open);
  await page.waitForFunction(() => /elements\. /.test(document.getElementById('live-status').textContent), null, { timeout: 120_000 });
}

test('nothing of the demo is fetched until the click, and the dialog stays closed', async () => {
  const before = site.requests.length;
  const { page, errors } = await openHome('light');
  await page.waitForTimeout(1500);
  const fetched = site.requests.slice(before).filter((p) => p.startsWith('/demo/'));
  assert.deepEqual(fetched, []);
  assert.equal(await page.evaluate(() => document.getElementById('live-dialog').open), false);
  assert.equal(await page.locator('iframe').count(), 0);
  assert.ok(await page.locator('#live-open').isVisible());
  assert.deepEqual(errors, []);
  await page.context().close();
});

test('the comparison shows live numbers for both engines, reruns warm, and Esc returns focus', async () => {
  const { page, errors } = await openHome('dark');
  await runComparison(page);
  for (const engine of ['axe', 'glance']) {
    for (const key of ['load', 'first', 'warm']) {
      const text = await page.locator(`[data-engine="${engine}"] [data-out="${key}"]`).textContent();
      assert.match(text, /^[\d,.]+ ms/, `${engine} ${key}: ${text}`);
    }
    assert.match(await page.locator(`[data-engine="${engine}"] [data-out="counts"]`).textContent(), /^\d+ · \d+ · \d+$/);
  }
  assert.match(await page.locator('#live-status').textContent(), /same rule ids and the same failing nodes/);
  assert.equal(await page.locator('iframe').count(), 2);
  await page.click('#live-again');
  await page.waitForFunction(() => /elements\. /.test(document.getElementById('live-status').textContent), null, { timeout: 120_000 });
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => document.getElementById('live-dialog').open), false);
  assert.equal(await page.evaluate(() => document.activeElement?.id), 'live-open');
  assert.deepEqual(errors, []);
  await page.context().close();
});

for (const [name, file] of Object.entries(ENGINES)) {
  test(`${name} finds no violation on the page with the dialog open`, async () => {
    const { page } = await openHome('light');
    await runComparison(page);
    await page.evaluate(readFileSync(resolve(root, file), 'utf8'));
    const violations = await page.evaluate(async () => {
      const r = await window.axe.run(document, { iframes: false });
      return r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
    });
    assert.deepEqual(violations, []);
    await page.context().close();
  });
}

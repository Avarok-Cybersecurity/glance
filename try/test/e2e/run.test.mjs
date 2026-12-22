// A Try now run as the visitor watches it, in Chromium on the built site and the production Worker
// (harness.mjs): rows appear as pages are queued, with a spinner and words while they wait, and
// fill in place; a progress bar counts finished pages; the table is aria-busy until the run ends;
// reduced motion stops the animation and keeps the words. And the free limit: the server refuses
// new browser sessions once the monthly budget is used, the crawl stops there, keeping finished
// rows, and the visitor is told when it resets. Screenshots of each state at 1280 and 390 px.
//   node site/build.mjs && node --test try/test/e2e/run.test.mjs
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { audit, misfits, openTry, SHOTS } from './browser.mjs';
import { startTryNow } from './harness.mjs';

const RUN_MS = 360_000;
// The start page's links answer slowly, so the run is caught with pages waiting and scanning.
const SLOW = { slowPaths: ['/about.html', '/products/', '/contact.html', '/team.html'], slowMs: 8_000 };

let browser;
before(async () => {
  mkdirSync(SHOTS, { recursive: true });
  browser = await chromium.launch();
});
after(async () => browser?.close());

/** Both widths of the section as it is now; at 390 px, in the phone layout, every cell fits. */
async function shoot(page, name) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator('#try').screenshot({ path: join(SHOTS, `${name}-1280.png`) });
  await page.setViewportSize({ width: 390, height: 900 });
  await page.locator('#try').screenshot({ path: join(SHOTS, `${name}-390.png`) });
  assert.deepEqual(await misfits(page), { bad: [], sideways: 0 }, `${name}: every cell fits at 390 px`);
  await page.setViewportSize({ width: 1280, height: 900 });
}

async function startCrawl(page, pages) {
  await page.fill('#try-url', 'https://shop.example/');
  await page.check('#try-crawl');
  await page.waitForFunction(() => /Bot check passed/.test(document.getElementById('try-crawl-note').textContent), null, { timeout: 60_000 });
  await page.fill('#try-pages', String(pages));
  await page.click('#try-start');
}

const state = (page) => page.evaluate(() => {
  const rows = [...document.querySelectorAll('#try-table tbody tr')];
  const progress = document.getElementById('try-progress');
  return {
    table: document.getElementById('try-table').getAttribute('aria-busy'),
    urls: rows.map((r) => r.querySelector('.try-url').textContent),
    busyRows: rows.filter((r) => r.getAttribute('aria-busy') === 'true').length,
    done: rows.filter((r) => r.querySelector('.try-score') !== null).length,
    notes: rows.map((r) => r.querySelector('td.try-wide[colspan], .try-unscanned')?.textContent ?? ''),
    progress: { value: progress.value, max: progress.max, text: document.getElementById('try-progress-text').textContent, shown: !progress.closest('[hidden]') },
  };
});

test('a run in motion: queued rows with spinners fill in place, a progress bar, aria-busy until done', async () => {
  const tn = await startTryNow({ turnstile: true, monthlySeconds: 36_000, ...SLOW, persist: false });
  const { page, errors } = await openTry(browser, tn.origin, 1280, []);
  try {
    await startCrawl(page, 5);
    // The start page is done and its links are listed, waiting or scanning (their answers are slow).
    await page.waitForFunction(() => document.querySelectorAll('#try-table tbody .try-score').length === 1
      && document.querySelectorAll('#try-table tbody tr[aria-busy="true"]').length === 3, null, { timeout: RUN_MS });
    const mid = await state(page);
    assert.equal(mid.table, 'true', 'the table is busy while the run goes on');
    assert.deepEqual(mid.urls, ['https://shop.example/', 'https://shop.example/about.html', 'https://shop.example/products/', 'https://shop.example/contact.html'],
      'the start page\'s links appear as rows as soon as they are queued');
    assert.deepEqual(mid.progress, { value: 1, max: 4, text: '1 of 4 pages scanned', shown: true });
    assert.ok(mid.notes.slice(1).every((n) => /^(Waiting|Scanning)$/.test(n)), `pending rows say so in words: ${mid.notes}`);
    // One spinner per waiting row, beside its words; decoration, hidden from assistive technology, and turning.
    const shownSpinners = await page.evaluate(() => [...document.querySelectorAll('#try-table tbody tr')]
      .map((r) => [...r.querySelectorAll('.try-spinner')].filter((s) => s.getClientRects().length > 0).length));
    assert.deepEqual(shownSpinners, [0, 1, 1, 1]);
    const spinners = page.locator('#try-table tbody tr[aria-busy="true"] .try-spinner');
    assert.equal(await page.locator('#try-table .try-spinner:not([aria-hidden="true"])').count(), 0);
    assert.equal(await spinners.first().evaluate((el) => getComputedStyle(el).animationName), 'try-spin');
    assert.match(await page.locator('#try-status').textContent(), /Scanned 1 page of up to 5; \d waiting\./);
    assert.deepEqual(await audit(page), { glance: [], 'axe-core': [] }, 'the working state has no violations');
    await shoot(page, 'midrun');
    // Reduced motion: the same state, standing still.
    await page.emulateMedia({ reducedMotion: 'reduce' });
    assert.equal(await spinners.first().evaluate((el) => getComputedStyle(el).animationName), 'none');
    assert.ok(await page.locator('#try-table tbody tr[aria-busy="true"] .try-working').first().isVisible());
    await page.emulateMedia({ reducedMotion: 'no-preference' });

    await page.waitForFunction(() => !document.getElementById('try-start').disabled, null, { timeout: RUN_MS });
    const end = await state(page);
    assert.equal(end.table, 'false');
    assert.equal(end.busyRows, 0);
    assert.equal(end.done, 5);
    assert.deepEqual(end.urls.slice(0, 4), mid.urls, 'each row filled in place, and pages found later come after');
    assert.deepEqual(end.progress, { value: 5, max: 5, text: '5 of 5 pages scanned', shown: true });
    assert.equal(await page.locator('#try-table img.try-thumb').count(), 5);
    assert.match(await page.locator('#try-status').textContent(), /Crawl finished: 5 pages scanned/);
    await shoot(page, 'finished');
    assert.deepEqual(errors, []);
  } finally {
    // The page first: a failed assertion leaves its run going, which would hold the Worker open.
    await page.context().close();
    await tn.dispose();
  }
});

test('the free limit: the server refuses new sessions, the crawl stops keeping what finished, and says when it resets', async () => {
  // One browser second a month: the start page uses it (charged in whole seconds, at least one).
  const tn = await startTryNow({ turnstile: true, monthlySeconds: 1, slowPaths: [], slowMs: 0, persist: false });
  const { page, errors } = await openTry(browser, tn.origin, 1280, []);
  try {
    await startCrawl(page, 5);
    await page.waitForFunction(() => document.getElementById('try-start').disabled, null, { timeout: 10_000 });
    await page.waitForFunction(() => !document.getElementById('try-start').disabled, null, { timeout: RUN_MS });
    const end = await state(page);
    assert.equal(end.done, 1, 'the page scanned before the limit keeps its row');
    assert.equal(end.urls.length, 4, 'the start page and the three pages queued after it');
    assert.deepEqual(end.notes.slice(1), Array(3).fill('Not scanned: free limit reached'));
    assert.equal(end.busyRows, 0);
    assert.equal(end.table, 'false');
    assert.deepEqual(end.progress, { value: 1, max: 4, text: '1 of 4 pages scanned; 3 not scanned (free limit reached)', shown: true },
      'only scanned pages fill the bar');
    const status = page.locator('#try-status');
    assert.match(await status.textContent(), /^Try now's free limit for this month is reached, so no new pages can be scanned for now\. It resets on 1 \w+ \d{4} at 00:00 UTC\.$/);
    assert.ok(await status.evaluate((el) => el.classList.contains('try-limit')));
    assert.ok(!tn.outbound.some((l) => /^GET https:\/\/shop\.example\/(about\.html|contact\.html|products\/)/.test(l)), 'no page after the limit was fetched');
    await shoot(page, 'limit');
    // A new run is refused too, with the same message.
    await page.uncheck('#try-crawl');
    await page.click('#try-start');
    await page.waitForFunction(() => /free limit/.test(document.getElementById('try-status').textContent)
      && !document.getElementById('try-start').disabled, null, { timeout: RUN_MS });
    assert.deepEqual((await state(page)).notes, ['Not scanned: free limit reached']);
    assert.deepEqual(await audit(page), { glance: [], 'axe-core': [] });
    assert.deepEqual(errors, []);
  } finally {
    // The page first: a failed assertion leaves its run going, which would hold the Worker open.
    await page.context().close();
    await tn.dispose();
  }
});

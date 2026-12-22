// The live comparison on a page by its address, in Chromium on the built site and the production
// Worker (harness.mjs): the address field starts as this page's address; another address is
// rendered by the cloud browser through Try now's route, and both engines (axe-core as a black box)
// load and run in that snapshot's compare-mode frames; the warm rounds run again on them; a refused
// address is reported in the dialog.
//   node site/build.mjs && node --test try/test/e2e/compare.test.mjs
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { openTry } from './browser.mjs';
import { startTryNow } from './harness.mjs';

const RUN_MS = 180_000;
let tn;
let browser;

before(async () => {
  tn = await startTryNow({ turnstile: false, monthlySeconds: 36_000, slowPaths: [], slowMs: 0, persist: false });
  browser = await chromium.launch();
});
after(async () => {
  await browser?.close();
  await tn?.dispose();
});

const out = (page, engine, key) => page.locator(`#live-dialog [data-engine="${engine}"] [data-out="${key}"]`).textContent();
const settled = (page, pattern) => page.waitForFunction((p) => new RegExp(p).test(document.getElementById('live-status').textContent)
  && !document.querySelector('#live-dialog .live-pages').disabled, pattern.source, { timeout: RUN_MS });

test('a page by its address: rendered by the Worker, both engines run in its snapshot', async () => {
  const { page, errors } = await openTry(browser, tn.origin, 1280, []);
  await page.goto(`${tn.origin}/#live`);
  await page.click('#live-open');
  // The sample page runs first, as before; the field holds this page's address, fragment removed.
  await settled(page, /elements\. /);
  assert.equal(await page.inputValue('#live-url'), `${tn.origin}/`);
  assert.match(await page.locator('#live-url-hint').textContent(), /rendered in a cloud browser by this site's server/);

  await page.fill('#live-url', 'https://shop.example/');
  await page.click('#live-url-go');
  await settled(page, /^Fixture Shop, [\d,]+ elements\. /);
  const status = await page.locator('#live-status').textContent();
  // The equivalence line is reported whatever it says: this test checks the path, not the engines.
  assert.match(status, /elements\. (Both engines reported the same rule ids|The engines differ on \d+ rules?: )/);
  for (const engine of ['axe', 'glance']) {
    assert.match(await out(page, engine, 'counts'), /^[1-9]\d* · \d+ · \d+$/, `${engine} found the fixture's violations`);
    assert.match(await out(page, engine, 'warm'), /ms \(7 of 7\)$/);
    assert.equal(await out(page, engine, 'size'), 'not measured');
    const src = await page.locator(`#live-dialog [data-frame="${engine}"] iframe`).getAttribute('src');
    assert.match(src, /^\/try\/api\/frame\/[0-9a-f]{32}\?t=[^&]+&mode=compare$/);
  }
  assert.ok(tn.outbound.includes('GET https://shop.example/'), 'the page was fetched by the Worker, not the browser');

  await page.click('#live-again');
  await settled(page, /^Fixture Shop, /);
  assert.match(await out(page, 'glance', 'warm'), /ms \(7 of 7\)$/);

  // A refused address: the Worker's reason, in the dialog.
  await page.fill('#live-url', 'http://127.0.0.1/');
  await page.click('#live-url-go');
  await settled(page, /^Stopped: /);
  assert.match(await page.locator('#live-status').textContent(), /This address cannot be scanned: the address is a loopback address\./);
  assert.deepEqual(errors, []);
  await page.context().close();
});

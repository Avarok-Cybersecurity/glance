// When a Try now run ends, the visitor is taken to its result: the results come into view and focus
// moves to their heading, so a keyboard or screen-reader user lands there too; with reduced motion
// the jump is instant. While it runs, Scan says it is working. A visitor who has meanwhile scrolled
// or moved focus elsewhere is left where they are. Chromium and WebKit, at 1440 and 390 px.
//   node site/build.mjs && node --test try/test/e2e/reveal.test.mjs
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { chromium, webkit } from 'playwright';
import { openTry } from './browser.mjs';
import { startTryNow } from './harness.mjs';

const SCAN_MS = 120_000;
// The about page answers slowly, so a test can act while its run is still going.
const SLOW = { slowPaths: ['/about.html'], slowMs: 6_000 };
const CONFIGS = [['chromium', chromium], ['webkit', webkit]].flatMap(([name, type]) => [1440, 390].map((width) => ({ name, type, width })));

let tn;
const browsers = {};
before(async () => {
  tn = await startTryNow({ turnstile: false, monthlySeconds: 36_000, ...SLOW, persist: false });
  for (const { name, type } of CONFIGS) browsers[name] ??= await type.launch();
});
after(async () => {
  for (const b of Object.values(browsers)) await b.close();
  await tn?.dispose();
});

/** The results' heading and summary: where each lies against the viewport, and what has focus. */
const where = (page) => page.evaluate(() => {
  const inView = (el) => {
    const r = el.getBoundingClientRect();
    return r.height > 0 && r.top >= 0 && r.bottom <= window.innerHeight && r.left >= 0 && r.right <= document.documentElement.clientWidth;
  };
  const heading = document.querySelector('.try-results-h');
  return {
    heading: inView(heading),
    summary: inView(document.getElementById('try-summary')),
    focus: document.activeElement === heading,
    scrollY: Math.round(window.scrollY),
  };
});

/** What the page showed as the run began and whether it has ended, recorded in the page: a run that
 *  fails at once is over before a poll from here could see it. */
const recordRun = (page) => page.evaluate(() => {
  window.run = { began: null, ended: false };
  const start = document.getElementById('try-start');
  new MutationObserver(() => {
    if (start.disabled) {
      window.run.began ??= {
        scan: start.textContent.trim(),
        status: document.getElementById('try-status').textContent,
        below: document.querySelector('.try-results-h').getBoundingClientRect().top >= window.innerHeight,
      };
    } else if (window.run.began !== null) window.run.ended = true;
  }).observe(start, { attributes: true, attributeFilter: ['disabled'] });
});
const began = async (page) => (await page.waitForFunction(() => window.run.began, null, { timeout: 10_000 })).jsonValue();
const ended = (page) => page.waitForFunction(() => window.run.ended, null, { timeout: SCAN_MS });

/** Types an address and presses Enter in the field, as a visitor does; checks the page says it is working. */
async function submit(page, url) {
  await recordRun(page);
  await page.fill('#try-url', url);
  await page.press('#try-url', 'Enter');
  const run = await began(page);
  assert.equal(run.scan, 'Scanning…', 'Scan says it is working');
  assert.match(run.status, /^Rendering /, 'the status line speaks at once');
  assert.ok(run.below, 'the results start below the viewport, so reaching them needs a scroll');
}

/** Where everything lies once the page has stopped scrolling: no movement for half a second. */
async function settled(page) {
  await page.evaluate(() => new Promise((resolve) => {
    let y = window.scrollY;
    let since = performance.now();
    const look = (now) => {
      if (window.scrollY !== y) { y = window.scrollY; since = now; }
      if (now - since > 500) resolve();
      else requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  }));
  return where(page);
}

for (const { name, width } of CONFIGS) {
  test(`${name} ${width} px: a finished scan brings its result into view and focus to it`, async () => {
    const { page, errors } = await openTry(browsers[name], tn.origin, width, []);
    try {
      await submit(page, 'shop.example');
      await ended(page);
      const at = await settled(page);
      assert.deepEqual({ heading: at.heading, summary: at.summary, focus: at.focus }, { heading: true, summary: true, focus: true });
      assert.match(await page.locator('#try-start').textContent(), /^Scan$/, 'Scan reads Scan again');
      assert.deepEqual(errors, []);
    } finally {
      await page.context().close();
    }
  });

  test(`${name} ${width} px: a failed scan brings its result into view and focus to it too`, async () => {
    const { page, errors } = await openTry(browsers[name], tn.origin, width, []);
    try {
      await submit(page, 'https://nowhere.example/');
      await ended(page);
      const at = await settled(page);
      assert.deepEqual({ heading: at.heading, focus: at.focus }, { heading: true, focus: true });
      assert.match(await page.locator('#try-table tbody').textContent(), /Not scanned/);
      assert.equal(await page.locator('#try-outcome').textContent(), await page.locator('#try-status').textContent(), 'the reason is said beside the results');
      assert.deepEqual(errors, []);
    } finally {
      await page.context().close();
    }
  });

  test(`${name} ${width} px: a visitor who scrolled away and moved focus is left where they are`, async () => {
    const { page, errors } = await openTry(browsers[name], tn.origin, width, []);
    try {
      await submit(page, 'https://shop.example/about.html');
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.locator('header.site a').first().focus();
      await ended(page);
      const at = await settled(page);
      assert.equal(at.scrollY, 0, 'the page did not scroll');
      assert.equal(at.focus, false, 'focus stayed where the visitor put it');
      assert.equal(await page.evaluate(() => document.activeElement?.closest('header.site') !== null), true);
      assert.deepEqual(errors, []);
    } finally {
      await page.context().close();
    }
  });
}

for (const { name, width } of [{ name: 'chromium', width: 390 }, { name: 'webkit', width: 1440 }]) {
  test(`${name} ${width} px, reduced motion: the result is in view the moment focus reaches it`, async () => {
    const { page, errors } = await openTry(browsers[name], tn.origin, width, []);
    try {
      await page.emulateMedia({ reducedMotion: 'reduce' });
      await submit(page, 'shop.example');
      await page.waitForFunction(() => document.activeElement === document.querySelector('.try-results-h'), null, { timeout: SCAN_MS, polling: 'raf' });
      const at = await where(page);
      assert.deepEqual({ heading: at.heading, focus: at.focus }, { heading: true, focus: true }, 'no smooth scroll still under way');
      assert.deepEqual(errors, []);
    } finally {
      await page.context().close();
    }
  });
}

// Pages that navigate themselves (meta refresh, top and nested) keep the document the harnesses
// loaded, under every loader: the ACT runner's and the differential's served and setContent
// paths. Real Chromium, as in the suites.
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { chromium } from 'playwright';
import { load as loadDifferential } from './differential/drivers.mjs';
import { load as loadAct } from './act/serve.mjs';

let browser;
let context;
beforeAll(async () => {
  browser = await chromium.launch();
  context = await browser.newContext();
  await context.route('**/*', (route) => route.abort());
});
afterAll(async () => { await browser.close(); });

const refreshing = (content, frameContent) => '<!doctype html><html lang="en"><head><title>t</title>'
  + `<meta http-equiv="refresh" content="${content}"></head><body><p>x</p>`
  + `<iframe srcdoc="<meta http-equiv='refresh' content='${frameContent}'><p>in frame</p>"></iframe></body></html>`;
const emptyRepo = mkdtempSync(join(tmpdir(), 'glance-hold-'));
const act = (page, html) => loadAct(page, emptyRepo, { actId: 'test00', expected: 'passed', n: 1, lang: 'html', code: html });
const served = (page, html) => loadDifferential(page, { html, served: true });
const setContent = (page, html) => loadDifferential(page, { html });
const IMMEDIATE = ['0', '0; url=/elsewhere', '0; url=https://example.org/'];
// setContent pages are held from the moment they load, so their refreshes are scheduled later.
// A served srcdoc frame reloading itself (no URL) never reaches the network, so its refresh names
// one (hold-navigation.mjs).
const DELAYED = ['1', '1; url=https://example.org/'];
const CASES = [
  ...IMMEDIATE.map((content) => ({ name: 'act', loader: act, content, frameContent: '0; url=/elsewhere', wait: 400 })),
  ...IMMEDIATE.map((content) => ({ name: 'differential served', loader: served, content, frameContent: '0; url=/elsewhere', wait: 400 })),
  ...DELAYED.map((content) => ({ name: 'differential setContent', loader: setContent, content, frameContent: content, wait: 1600 })),
];

describe('hold navigation', () => {
  it.each(CASES)('$name keeps the document when it refreshes itself ($content)', async ({ loader, content, frameContent, wait }) => {
    const page = await context.newPage();
    try {
      await loader(page, refreshing(content, frameContent));
      const url = page.url();
      await page.evaluate(() => { window.__marker = 1; });
      await page.waitForTimeout(wait);
      expect(await page.evaluate(() => window.__marker)).toBe(1);
      expect(page.url()).toBe(url);
      expect(await page.frames()[1].evaluate(() => document.body.textContent)).toBe('in frame');
    } finally {
      await page.close();
    }
  });
});

// An <object> and an <iframe> naming URLs nobody serves: the object detaches (fallback), the
// iframe commits an error document, both around the load event. Once load() returns the frame
// tree must be still, so every frame it lists can be evaluated in.
const failing = '<!doctype html><html lang="en"><head><title>t</title></head><body>'
  + '<object data="/invalid/url/index.html"></object><iframe src="/missing.html"></iframe></body></html>';
const FRAME_CASES = [
  { name: 'act', loader: act }, { name: 'differential served', loader: served }, { name: 'differential setContent', loader: setContent },
];

describe('failed nested navigations', () => {
  it.each(FRAME_CASES)('$name returns with every frame settled', async ({ loader }) => {
    for (let i = 0; i < 5; i++) {
      const page = await context.newPage();
      try {
        await loader(page, failing);
        const frames = page.frames();
        expect(frames.filter((f) => f.isDetached())).toEqual([]);
        for (const f of frames) await f.evaluate(() => document.readyState);
      } finally {
        await page.close();
      }
    }
  });
});

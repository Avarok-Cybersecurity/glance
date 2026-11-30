// The case documents are UTF-8 text from the ACT rule pages: served without a charset, an HTML
// case is decoded as windows-1252 and its non-ASCII text arrives mangled ("é" as "Ã©"). Real
// Chromium, as in the runner.
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { chromium } from 'playwright';
import { load } from './serve.mjs';

let browser;
let context;
beforeAll(async () => {
  browser = await chromium.launch();
  context = await browser.newContext();
  await context.route('**/*', (route) => route.abort());
});
afterAll(async () => { await browser.close(); });

const TEXT = 'Café 日本語 Ελληνικά';
const CASES = [
  { lang: 'html', code: `<!doctype html><html lang="fr"><head><title>t</title></head><body><p>${TEXT}</p></body></html>` },
  { lang: 'xhtml', code: `<html xmlns="http://www.w3.org/1999/xhtml" lang="fr"><head><title>t</title></head><body><p>${TEXT}</p></body></html>` },
  { lang: 'svg', code: `<svg xmlns="http://www.w3.org/2000/svg"><text>${TEXT}</text></svg>` },
];
const repo = mkdtempSync(join(tmpdir(), 'glance-serve-'));

describe('load', () => {
  it.each(CASES)('keeps non-ASCII text in a $lang case', async ({ lang, code }) => {
    const page = await context.newPage();
    try {
      await load(page, repo, { actId: 'test00', expected: 'passed', n: 1, lang, code });
      expect(await page.evaluate(() => document.documentElement.textContent)).toContain(TEXT);
    } finally {
      await page.close();
    }
  });
});

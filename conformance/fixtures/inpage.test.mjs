import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { chromium } from 'playwright';
import { injectMissing, pageErrorLine, runRule } from './inpage.mjs';

// A stand-in engine (not glance, not the reference): records how often it was evaluated and
// answers run() with the context and options it was given.
const FAKE = `window.axe = { copies: (window.axe?.copies ?? 0) + 1,
  run: async (context, options) => ({ context, rule: options.runOnly.values[0] }) };`;

let browser;
beforeAll(async () => { browser = await chromium.launch(); });
afterAll(async () => { await browser?.close(); });

describe('injectMissing', () => {
  it('evaluates the engine into a page without one', async () => {
    const page = await browser.newPage();
    await page.setContent('<p>x</p>');
    await injectMissing(page, FAKE);
    expect(await page.evaluate(() => window.axe.copies)).toBe(1);
    await page.close();
  });
  it('leaves an engine the page already loaded alone', async () => {
    const page = await browser.newPage();
    await page.setContent(`<script>${FAKE}</script><p>x</p>`);
    await injectMissing(page, FAKE);
    expect(await page.evaluate(() => window.axe.copies)).toBe(1);
    await page.close();
  });
});

describe('runRule', () => {
  it('runs on the given context with only the given rule', async () => {
    const page = await browser.newPage();
    await page.setContent('<div id="fixture"></div>');
    expect(await runRule(page, FAKE, '#fixture', 'list')).toEqual({ ok: { context: '#fixture', rule: 'list' } });
    await page.close();
  });
});

describe('pageErrorLine', () => {
  it('keeps the name and the first line of the message', () => {
    expect(pageErrorLine({ name: 'ReferenceError', message: 'x is not defined\n    at y' })).toBe('ReferenceError: x is not defined');
  });
  it('clips a long message', () => {
    expect(pageErrorLine({ name: 'Error', message: 'a'.repeat(200) })).toBe(`Error: ${'a'.repeat(160)}...`);
  });
});

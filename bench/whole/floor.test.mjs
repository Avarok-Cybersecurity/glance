// The floor run traces one load's reads and replays them on another, so the two loads must build
// the same page. A page that draws ids from Math.random (wiki-ww2) builds the same rows only when
// every load draws the same sequence: two floor loads of one page must agree on it.
import { chromium } from 'playwright';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { openFloorPage } from './floor.mjs';

// app-small is generated (setContent), so no HAR is read; the directory is never opened.
const NO_HAR = 'no-har-for-generated-pages';
let browser;
beforeAll(async () => { browser = await chromium.launch(); });
afterAll(async () => { await browser?.close(); });

async function draws(id) {
  const { context, page } = await openFloorPage(browser, id, NO_HAR);
  const xs = await page.evaluate(() => Array.from({ length: 8 }, () => Math.random()));
  await context.close();
  return xs;
}

describe('floor.mjs page loads', () => {
  it('draw the same Math.random sequence on every load of a page', async () => {
    const first = await draws('app-small');
    expect(new Set(first).size).toBe(first.length);
    expect(await draws('app-small')).toEqual(first);
  });
});

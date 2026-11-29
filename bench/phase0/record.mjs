// Records each page once (network on) into a HAR so the timed runs replay offline.
import { chromium } from 'playwright';
import { PAGES } from './pages.mjs';

const browser = await chromium.launch();
for (const { id, url } of PAGES) {
  const context = await browser.newContext({
    recordHar: { path: `har/${id}.har`, content: 'embed' },
    viewport: { width: 1280, height: 900 },
  });
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'load', timeout: 120000 });
  await page.waitForTimeout(2000);
  const n = await page.evaluate(() => document.getElementsByTagName('*').length);
  console.log(id, url, 'elements', n);
  await context.close();
}
await browser.close();

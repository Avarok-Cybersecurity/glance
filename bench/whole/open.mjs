// Opens one benchmark workload (bench/pages.mjs) in a fresh context: a generated page through
// setContent, a recorded one replayed from `<harDir>/<id>.har` with every other request aborted.
import { resolve } from 'node:path';
import { WORKLOADS } from '../pages.mjs';

export async function openWorkload(browser, id, harDir) {
  const w = WORKLOADS[id];
  if (w === undefined) throw new Error(`unknown workload ${id}`);
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  if (w.html !== undefined) {
    await page.setContent(w.html, { waitUntil: 'load' });
  } else {
    await context.routeFromHAR(resolve(harDir, `${id}.har`), { notFound: 'abort' });
    await page.goto(w.url, { waitUntil: 'load', timeout: 120000 });
    await page.waitForTimeout(500);
  }
  return { context, page };
}

// Opens one benchmark workload (bench/pages.mjs) in a fresh context: a generated page through
// setContent, a recorded one replayed from `<harDir>/<id>.har` with every other request aborted.
// openSeededWorkload also fixes Math.random, for harnesses that compare two loads.
import { resolve } from 'node:path';
import { WORKLOADS } from '../pages.mjs';

/** Installed before any page script: Math.random as a fixed xorshift sequence, so ids a page
 * generates at random (mdn-elements' `uid_…`, lit's markers) are the same on every load. */
function seededRandom() {
  let s = 0x2545f491;
  Math.random = () => {
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return (s >>> 0) / 4294967296;
  };
}

export function openWorkload(browser, id, harDir) {
  return open(browser, id, harDir, []);
}

/** openWorkload with Math.random seeded, for comparing two loads node by node. */
export function openSeededWorkload(browser, id, harDir) {
  return open(browser, id, harDir, [seededRandom]);
}

async function open(browser, id, harDir, inits) {
  const w = WORKLOADS[id];
  if (w === undefined) throw new Error(`unknown workload ${id}`);
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  for (const init of inits) await context.addInitScript(init);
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

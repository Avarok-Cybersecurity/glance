// Fidelity: the Try now path (cloud browser render, sanitized snapshot, glance in a sandboxed frame)
// against glance run in the live fixture page with its scripts running. Every rule's violation, pass
// and incomplete node counts must agree on every fixture page; fidelity.html holds the cases a
// snapshot could plausibly get wrong (contrast over images and under opacity, links in text, small
// targets, a sticky header, pseudo-element text, script-set form values, shadow roots, late content).
//   node site/build.mjs && node --test try/test/e2e/fidelity.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { fixtureFile, ROOT, SITES, startTryNow } from './harness.mjs';

const PAGES = ['/', '/about.html', '/contact.html', '/products/', '/products/lamp.html', '/team.html', '/fidelity.html'];
const ENGINE = readFileSync(join(ROOT, 'dist/glance.min.js'), 'utf8');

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

const counts = (results) => {
  const out = {};
  for (const kind of ['violations', 'passes', 'incomplete']) {
    for (const rule of results[kind]) out[`${rule.id} ${kind}`] = rule.nodes.length;
  }
  return out;
};

async function snapshotScan(path, n) {
  const res = await fetch(`${tn.origin}/try/api/render`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'empty', 'CF-Connecting-IP': `192.0.2.${n}` },
    body: JSON.stringify({ url: `https://shop.example${path}`, crawl: null }),
  });
  assert.equal(res.status, 200, path);
  const { frame } = await res.json();
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const host = await ctx.newPage();
  await host.goto(`${tn.origin}/`);
  // The same frame the section makes (src/web/frame.ts): sandbox allow-scripts, 1280 x 800.
  const results = await host.evaluate((src) => new Promise((resolve, reject) => {
    const f = document.createElement('iframe');
    f.setAttribute('sandbox', 'allow-scripts');
    f.style.cssText = 'position:absolute;left:-10000px;width:1280px;height:800px;border:0';
    setTimeout(() => reject(new Error('the scan frame sent no result within 60 s')), 60_000);
    addEventListener('message', (e) => {
      if (e.source !== f.contentWindow) return;
      if (e.data.type === 'glance-try-result') resolve(e.data.results);
      else reject(new Error(e.data.message));
    });
    f.src = src;
    document.body.append(f);
  }), frame);
  await ctx.close();
  return counts(results);
}

async function liveScan(path) {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const page = await ctx.newPage();
  await page.route('https://shop.example/**', (route) => {
    const file = fixtureFile(SITES['shop.example'], new URL(route.request().url()).pathname);
    return file === undefined ? route.fulfill({ status: 404, body: '' }) : route.fulfill({ body: file.body, contentType: file.type });
  });
  await page.goto(`https://shop.example${path}`, { waitUntil: 'load' });
  await page.waitForTimeout(1500); // the render's settle time (TRY.render.settleMs): late content is in both or neither
  await page.addScriptTag({ content: ENGINE });
  const results = await page.evaluate(async () => {
    await document.fonts.ready;
    const r = await window.axe.run(document, { iframes: false });
    const trim = (rules) => rules.map((x) => ({ id: x.id, nodes: x.nodes.map(() => null) }));
    return { violations: trim(r.violations), passes: trim(r.passes), incomplete: trim(r.incomplete) };
  });
  await ctx.close();
  return counts(results);
}

test('a snapshot scan finds what a live scan finds, rule by rule, on every fixture page', async () => {
  for (const [i, path] of PAGES.entries()) {
    const snapshot = await snapshotScan(path, i + 1);
    const live = await liveScan(path);
    assert.deepEqual(snapshot, live, path);
    assert.ok(live['color-contrast passes'] > 0, `${path}: the scan checked text`);
  }
});

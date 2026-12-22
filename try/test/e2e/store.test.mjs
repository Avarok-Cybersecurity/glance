// A snapshot is stored where the next request finds it, whichever machine answers: rendered by one
// Worker instance, then served by a fresh instance that keeps only the first one's Durable Object
// data, with the Cache API's data deleted in between. A Cache API store fails this; the snapshot
// store passes it (try/src/worker/snapshot-store.ts).
//   node site/build.mjs && node --test try/test/e2e/store.test.mjs
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { client, startTryNow } from './harness.mjs';

const dir = mkdtempSync(join(tmpdir(), 'try-now-store-'));
after(() => rmSync(dir, { recursive: true, force: true }));

const start = () => startTryNow({ turnstile: false, monthlySeconds: 36_000, slowPaths: [], slowMs: 0, persist: dir });
const as = (dest) => ({ 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': dest });

/** Every "cache" directory under the persisted data: the Cache API's, and only it. */
function cacheDirs(root) {
  const found = [];
  for (const e of readdirSync(root, { withFileTypes: true, recursive: true })) {
    if (e.isDirectory() && e.name === 'cache') found.push(join(e.parentPath, e.name));
  }
  return found;
}

test('frame, image and thumbnail are served by another instance, with the Cache API emptied', async () => {
  const first = await start();
  let page;
  try {
    const res = await client(first).render('https://shop.example/');
    assert.equal(res.status, 200);
    page = await res.json();
  } finally {
    await first.dispose();
  }
  const caches = cacheDirs(dir);
  for (const c of caches) rmSync(c, { recursive: true, force: true });

  const second = await start();
  try {
    const a = client(second);
    const frame = await a.get(page.frame, as('iframe'));
    assert.equal(frame.status, 200, 'the frame is found by a fresh instance');
    const html = await frame.text();
    assert.match(html, /Fixture Shop/);
    const image = /\/try\/api\/asset\/[0-9a-f]{32}\/\d+\?t=[^"')\s]+/.exec(html);
    assert.ok(image, 'the snapshot names a stored image');
    const img = await a.get(image[0].replaceAll('&amp;', '&'), as('image'));
    assert.equal(img.status, 200);
    assert.match(img.headers.get('content-type'), /^image\//);
    const thumb = await a.get(page.thumbnail, as('image'));
    assert.equal(thumb.status, 200);
    assert.equal(thumb.headers.get('content-type'), 'image/webp');
    assert.ok((await thumb.arrayBuffer()).byteLength > 0);
  } finally {
    await second.dispose();
  }
});

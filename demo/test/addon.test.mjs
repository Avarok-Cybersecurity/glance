// The add-on against the site template's own contract (site/lib/addon.mjs), and its integrity pin.
// Needs `npm run build` (dist/glance.min.js); the first run fetches axe-core's tarball.
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';
import { validateAddon } from '../../site/lib/addon.mjs';
import addon, { AXE_INTEGRITY, sri } from '../addon.mjs';

const root = resolve(import.meta.dirname, '../..');
const args = (at) => ({ root: at, config: {}, refresh: { replaces: { version: '4.14.1' } }, pkg: { version: '0.1.0' } });

test('the add-on result passes the template contract and serves no page', async () => {
  const result = validateAddon(await addon(args(root)), 'demo/addon.mjs');
  assert.deepEqual(result.csp, { selfScripts: true, wasm: true, workers: false, frames: false });
  assert.deepEqual(Object.keys(result.files).sort(),
    ['demo/axe.min.js', 'demo/boot.mjs', 'demo/config.json', 'demo/glance.min.js', 'demo/harness.mjs', 'demo/remote/host.mjs']);
  assert.match(result.home.endOfMain, /data-axe-integrity="sha384-[A-Za-z0-9+/=]+"/);
});

test('a tarball that does not match the pinned integrity stops the build', async () => {
  const at = mkdtempSync(join(tmpdir(), 'glance-demo-'));
  try {
    mkdirSync(join(at, 'demo/.build'), { recursive: true });
    mkdirSync(join(at, 'dist'));
    writeFileSync(join(at, 'demo/.build/axe-core-4.14.1.tgz'), 'not the published tarball');
    writeFileSync(join(at, 'dist/glance.min.js'), '');
    cpSync(join(root, 'rules.json'), join(at, 'rules.json'));
    await assert.rejects(addon(args(at)), /tarball integrity sha512-\S+ is not the pinned/);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a version with no pinned integrity, or a missing glance build, is an error', async () => {
  await assert.rejects(addon({ ...args(root), refresh: { replaces: { version: '0.0.0' } } }), /no pinned integrity for axe-core 0.0.0/);
  const at = mkdtempSync(join(tmpdir(), 'glance-demo-'));
  try {
    await assert.rejects(addon(args(at)), /dist\/glance.min.js is missing; run npm run build first/);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('sri hashes bytes as the browser does', () => {
  assert.equal(sri('sha384', Buffer.from('')), 'sha384-OLBgp1GsljhM2TJ+sbHjaiH9txEUvgdDTAzHv2P24donTt6/529l+9Ua0vFImLlb');
  assert.match(AXE_INTEGRITY['4.14.1'], /^sha512-/);
});

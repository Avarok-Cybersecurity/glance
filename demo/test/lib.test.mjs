// The live demo's pure parts: the tar reader, the sample pages and the home-page markup.
//   node --test demo/test/*.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { CSS, SCRIPT, credit, homeMarkup } from '../lib/markup.mjs';
import { largePage, smallPage } from '../lib/pages.mjs';
import { extractFile } from '../lib/tar.mjs';

/** A minimal ustar archive of `entries` ([path, text]), as npm writes them. */
function tar(entries) {
  const blocks = entries.flatMap(([path, text]) => {
    const header = Buffer.alloc(512);
    header.write(path, 0);
    header.write(`${Buffer.byteLength(text).toString(8).padStart(11, '0')}\0`, 124);
    header.write('0', 156);
    const body = Buffer.alloc(Math.ceil(Buffer.byteLength(text) / 512) * 512);
    body.write(text);
    return [header, body];
  });
  return Buffer.concat([...blocks, Buffer.alloc(1024)]);
}

test('extractFile returns the named entry byte for byte', () => {
  const big = 'x'.repeat(700);
  const archive = tar([['package/LICENSE', 'licence'], ['package/axe.min.js', big], ['package/package.json', '{}']]);
  assert.equal(extractFile(archive, 'package/axe.min.js').toString(), big);
  assert.equal(extractFile(archive, 'package/package.json').toString(), '{}');
});

test('extractFile fails when the entry is missing or duplicated', () => {
  assert.throws(() => extractFile(tar([['package/a.js', 'a']]), 'package/axe.min.js'), /exactly one package\/axe.min.js, found 0/);
  assert.throws(() => extractFile(tar([['package/a.js', 'a'], ['package/a.js', 'b']]), 'package/a.js'), /found 2/);
});

test('extractFile fails on an entry that runs past the archive', () => {
  const archive = tar([['package/a.js', 'a'.repeat(600)]]).subarray(0, 700);
  assert.throws(() => extractFile(archive, 'package/a.js'), /runs past the end/);
});

const elements = (html) => (html.match(/<[a-z][a-z0-9]*[\s>]/g) ?? []).length;

test('the sample pages carry no inline style, which the inherited CSP would block', () => {
  for (const page of [smallPage(), largePage(['<h1>Doc</h1><p>a</p>'])]) {
    assert.doesNotMatch(page.html, /<style|\sstyle=|<script/i);
    assert.match(page.html, /^<!doctype html><html lang="en">/);
    assert.ok(page.css.length > 0);
  }
});

test('the small page is the ~300-element app page of the phase 0 profile', () => {
  const n = elements(smallPage().html);
  assert.ok(n > 250 && n < 350, `${n} elements`);
});

test('largePage needs at least one section', () => {
  assert.throws(() => largePage([]), /at least one/);
  assert.match(largePage(['<p>a</p>', '<p>b</p>']).html, /<article><p>a<\/p><\/article>\n<article><p>b<\/p><\/article>/);
});

const input = {
  versions: { axe: '4.14.1', glance: '0.1.0' },
  sizes: { axe: 650000, glance: 970000, config: 730000 },
  ruleCount: 64,
  files: { axe: 'demo/axe.min.js', glance: 'demo/glance.min.js', config: 'demo/config.json' },
  integrity: { axe: 'sha384-a', glance: 'sha384-b' },
  axeSource: 'https://github.com/dequelabs/axe-core/tree/v4.14.1',
};

test('the home markup loads nothing: no script, iframe, image or stylesheet until the click', () => {
  const { afterStats, endOfMain } = homeMarkup(input);
  for (const html of [afterStats, endOfMain]) assert.doesNotMatch(html, /<script|<iframe|<img|<link|\ssrc=/i);
  assert.match(afterStats, /\(2,350 kB in all\)/);
  assert.match(afterStats, /same 64 rules/);
});

test('the dialog names itself, states the conditions and credits the reference with its licence and source', () => {
  const { endOfMain } = homeMarkup(input);
  assert.match(endOfMain, /<dialog[^>]* aria-labelledby="live-title"/);
  assert.match(endOfMain, /id="live-title"/);
  assert.match(endOfMain, /Measured on your device, one engine at a time, same page/);
  assert.match(endOfMain, /data-axe-integrity="sha384-a"/);
  for (const html of [endOfMain, credit(input)]) {
    assert.match(html, /Mozilla Public License 2\.0/);
    assert.match(html, /href="https:\/\/github.com\/dequelabs\/axe-core\/tree\/v4.14.1">source</);
  }
});

test('the inline script imports the dialog only inside the click handler', () => {
  const click = SCRIPT.indexOf("addEventListener('click'");
  assert.ok(click > 0);
  assert.ok(SCRIPT.indexOf('import(') > click, 'import() must come after the click listener');
  assert.equal(SCRIPT.match(/import\(/g).length, 1);
});

test('the section is shown only where script runs', () => {
  assert.match(CSS, /\.live \{ display: none;/);
  assert.match(CSS, /\.js \.live \{ display: block; \}/);
});

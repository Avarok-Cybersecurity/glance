// The walk records each row's root (document or a shadow root) without asking every node for
// getRootNode(): children inherit their parent's root, a host's shadow children take its shadow
// root. Slotted nodes keep the root of the tree they belong to, nested slots included.
import { build } from 'esbuild';
import { resolve } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, type Harness } from './page.js';

let h: Harness;
let entry: string;
beforeAll(async () => {
  h = await harness();
  const out = await build({
    entryPoints: [resolve(import.meta.dirname, '../../dev/walk-roots-entry.ts')],
    bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
  });
  entry = out.outputFiles[0]?.text ?? '';
});
afterAll(async () => { await h.close(); });

const BODY = [
  '<div id="outer"><span id="light">light <b>text</b></span><i slot="named">named</i></div>',
  '<div id="plain"><p>no shadow</p></div>',
  '<script>',
  "const o = document.getElementById('outer').attachShadow({ mode: 'open' });",
  "o.innerHTML = '<section><slot></slot><div id=\"inner\"><slot name=\"named\" slot=\"x\"></slot><em>inner light</em></div></section>';",
  "const i = o.getElementById('inner').attachShadow({ mode: 'open' });",
  "i.innerHTML = '<p>deep <slot name=\"x\"></slot><slot></slot></p>';",
  "const c = document.getElementById('plain').attachShadow({ mode: 'closed' });",
  "c.innerHTML = '<b>closed</b>';",
  '</script>',
].join('');

describe('walk roots', () => {
  it('records the root getRootNode() gives for every row', async () => {
    const page = await h.open(doc(BODY));
    await page.evaluate(entry);
    const { got, want } = await page.evaluate(() => (window as unknown as { __glanceRoots: () => { got: number[]; want: number[] } }).__glanceRoots());
    expect(want.filter((r) => r > 0).length).toBeGreaterThan(4);
    expect(new Set(want).size).toBe(3);
    expect(got).toEqual(want);
  });
});

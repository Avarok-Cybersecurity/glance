// The elements the host says may own a positioned ::before/::after are a superset of those that
// do (so color-contrast never skips one), much smaller than every element, and the answer is
// "unknown" (null) where the style sheets cannot be reasoned about.
import { build } from 'esbuild';
import { resolve } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, type Harness } from './page.js';

let h: Harness;
let entry: string;
beforeAll(async () => {
  h = await harness();
  const out = await build({
    entryPoints: [resolve(import.meta.dirname, '../../dev/pseudo-owners-entry.ts')],
    bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
  });
  entry = out.outputFiles[0]?.text ?? '';
});
afterAll(async () => { await h.close(); });

interface Answer { owners: number[] | null; positioned: number[]; elements: number }

async function answer(body: string): Promise<Answer> {
  const page = await h.open(doc(body));
  await page.evaluate(entry);
  return page.evaluate(() => (window as unknown as { __glanceOwners: () => Answer }).__glanceOwners());
}

const STYLE = `<style>
*, *::before, *::after { box-sizing: border-box }
.a::before { content: ''; position: absolute; background: red }
.b > ::after { position: fixed }
.c:after { content: 'x' }
@media (min-width: 1px) { .d .e::before { position: absolute; content: '' } }
.t::after { all: initial }
.f::before { @media (min-width: 1px) { position: absolute } content: '' }
.n { & > .m::after { content: ''; position: absolute } .k &::before { position: absolute; content: '' } }
</style>`;
const ELEMENTS = '<p class="a">a</p><div class="b"><i>b</i></div><p class="c">c</p><div class="d"><span class="e">e</span></div><p class="t">t</p><p class="f">f</p><div class="n"><span class="m">m</span></div><div class="k"><p class="n">k</p></div>';
const PLAIN = Array.from({ length: 20 }, (_, i) => `<p>plain ${i}</p>`).join('');

describe('pseudo owners', () => {
  it('cover every element with a positioned pseudo-element, and few others', async () => {
    const a = await answer(STYLE + ELEMENTS + PLAIN);
    expect(a.positioned.length).toBe(6);
    const owners = a.owners;
    if (owners === null) throw new Error('expected an answer');
    for (const row of a.positioned) expect(owners[row]).toBe(1);
    expect(owners.filter((v) => v === 0).length).toBeGreaterThan(20);
  });

  it('cover a rule in an adopted style sheet', async () => {
    const script = "<script>const s = new CSSStyleSheet(); s.replaceSync('.g::before { content: \"\"; position: absolute }'); document.adoptedStyleSheets = [s];</script>";
    const a = await answer(`<p class="g">g</p>${PLAIN}${script}`);
    if (a.owners === null) throw new Error('expected an answer');
    expect(a.positioned.length).toBe(1);
    for (const row of a.positioned) expect(a.owners[row]).toBe(1);
  });

  it('are unknown where a pseudo-element name appears in a string', async () => {
    const a = await answer(`<style>[title="::before"]::after { content: ''; position: absolute }</style><p title="::before">t</p>${PLAIN}`);
    expect(a.positioned.length).toBe(1);
    expect(a.owners).toBeNull();
  });

  it('are unknown for a rule that reaches across a shadow boundary', async () => {
    const script = "<script>const r = document.getElementById('h').attachShadow({ mode: 'open' }); r.innerHTML = '<style>:host::before { content: \"\"; position: absolute }</style><b>x</b>';</script>";
    const a = await answer(`<div id="h"></div>${PLAIN}${script}`);
    expect(a.positioned.length).toBe(1);
    expect(a.owners).toBeNull();
  });
});

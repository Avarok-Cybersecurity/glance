// axe.utils.getElementSource (api-utils.md) on elements around the 300-character limit, and its
// cost: an element whose markup cannot fit is never serialised whole (its outerHTML is not
// read; the opening tag comes from a detached shallow clone), since on large pages that serialisation was a quarter of the run (bench profile).
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, inject, type Harness } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

const pad = (n: number): string => 'x'.repeat(n);
// Text whose serialisation is longer than its characters: & < > and U+00A0 become entities.
const ENTITIES = '&amp;&lt;&gt;&nbsp;'.repeat(40);
const BODY = [
  `<div id="fits">${pad(270)}</div>`,
  `<p id="exact">${pad(300 - '<p id="exact"></p>'.length)}</p>`,
  `<p id="over">${pad(301 - '<p id="over"></p>'.length)}</p>`,
  `<p id="entities">${ENTITIES}</p>`,
  `<p id="attrs" title="${'&quot;'.repeat(60)}">a</p>`,
  `<section id="big">${'<p>para <a href="#x">link</a></p>'.repeat(400)}</section>`,
  '<ul id="nested"><li>a<!-- a comment that is long enough to count for something --></li><li><template>' + pad(10) + '</template></li></ul>',
  '<p id="void"><img id="img" alt=""></p>',
  `<svg id="svg" viewBox="0 0 10 10"><title>${pad(100)}</title><g>${'<rect width="1" height="1"/>'.repeat(20)}</g></svg>`,
].join('');

describe('getElementSource', () => {
  it('gives the outer HTML when it fits and the opening tag when it does not', async () => {
    const page = await h.open(doc(BODY));
    await inject(h, page);
    const out = await page.evaluate(() => {
      const img = document.getElementById('img') as Element;
      img.appendChild(document.createTextNode('x'.repeat(400)));
      const ids = ['fits', 'exact', 'over', 'entities', 'attrs', 'big', 'nested', 'void', 'img', 'svg'];
      return ids.map((id) => {
        const el = document.getElementById(id) as Element;
        const outer = el.outerHTML;
        return { id, got: window.axe.utils.getElementSource(el), outer, fits: outer.length <= 300 };
      });
    });
    for (const o of out) {
      if (o.fits) expect(o.got, o.id).toBe(o.outer);
      else expect(o.got.length <= 300 && o.got.startsWith('<') && o.got !== o.outer, o.id).toBe(true);
    }
    expect(out.filter((o) => o.fits).map((o) => o.id)).toEqual(['fits', 'exact', 'nested', 'void', 'img']);
  });

  it('never serialises a subtree that cannot fit', async () => {
    const page = await h.open(doc(BODY));
    await inject(h, page);
    const reads = await page.evaluate(() => {
      const desc = Object.getOwnPropertyDescriptor(Element.prototype, 'outerHTML') as PropertyDescriptor;
      const seen: string[] = [];
      Object.defineProperty(Element.prototype, 'outerHTML', {
        configurable: true,
        get(this: Element) { if (this.isConnected) seen.push(this.id || this.localName); return (desc.get as () => string).call(this); },
      });
      for (const id of ['big', 'entities', 'over']) window.axe.utils.getElementSource(document.getElementById(id));
      window.axe.utils.getElementSource(document.body);
      Object.defineProperty(Element.prototype, 'outerHTML', desc);
      return seen;
    });
    // A lower bound under the limit still needs the read: `entities` is 160 characters that
    // serialise to 760, and `over` is 301 with its attribute uncounted. The large subtrees
    // are never read.
    expect(reads).toEqual(['entities', 'over']);
  });
});

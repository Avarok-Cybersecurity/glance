// ElementInternals ARIA semantics in Chromium (integration-fixtures.md §6(a), api-frames.md §
// externalAPIs): internals a page exposes, internals kept private, and data a harness supplies.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, inject, type Harness, type R } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

const DEFINE = `<script>
customElements.define('x-li', class extends HTMLElement { constructor() { super(); this._internals = this.attachInternals(); this._internals.role = 'listitem'; } });
customElements.define('x-li-private', class extends HTMLElement { #i; constructor() { super(); this.#i = this.attachInternals(); this.#i.role = 'listitem'; } });
</script>`;

type Groups = Record<string, string>;

/** Each target's group for one rule. */
function groupsOf(r: R, rule: string): Groups {
  const out: Groups = {};
  for (const g of ['passes', 'incomplete', 'violations'] as const) {
    for (const n of r[g].find((x) => x.id === rule)?.nodes ?? []) out[n.target.join(' ')] = g;
  }
  return out;
}

describe('ElementInternals', () => {
  it('reads internals a page exposes and not those kept in a private field', async () => {
    const page = await h.open(doc(`${DEFINE}<ul id="exposed"><x-li>a</x-li></ul><ul id="private"><x-li-private>a</x-li-private></ul>`));
    await inject(h, page);
    const r = (await page.evaluate(() => window.axe.run({ runOnly: ['list'] }))) as R;
    expect(groupsOf(r, 'list')).toEqual({ '#exposed': 'passes', '#private': 'violations' });
  });

  it('trusts externalAPIs data alone, for elements never defined, in run and runPartial', async () => {
    const body = `${DEFINE}<x-undef id="u" role="checkbox">a</x-undef><ul id="exposed"><x-li>a</x-li></ul>`;
    const page = await h.open(doc(body));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      axe.externalAPIs({ getElementInternals: () => Promise.resolve([{ ancestry: ['#u'], internals: { ariaChecked: 'true' } }]) });
      const run = await axe.run({ runOnly: ['aria-required-attr', 'list'] });
      const partial = await axe.runPartial(document, { runOnly: ['aria-required-attr'] });
      const finished = await axe.finishRun([partial], { runOnly: ['aria-required-attr'] });
      axe.externalAPIs({});
      const cleared = await axe.run({ runOnly: ['aria-required-attr'] });
      return { run, finished, cleared };
    }) as { run: R; finished: R; cleared: R };
    expect(groupsOf(out.run, 'aria-required-attr')).toEqual({ '#u': 'passes' });
    expect(groupsOf(out.run, 'list')).toEqual({ '#exposed': 'violations' });
    expect(groupsOf(out.finished, 'aria-required-attr')).toEqual({ '#u': 'passes' });
    expect(groupsOf(out.cleared, 'aria-required-attr')).toEqual({ '#u': 'violations' });
  });
});

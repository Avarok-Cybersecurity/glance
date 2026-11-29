// configure() custom checks and rules evaluated in JS (api-configure.md), in Chromium.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, inject, type Harness, type R } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

describe('custom checks and rules', () => {
  it('runs a custom rule over its selector, with this.data, messages and matches', async () => {
    const page = await h.open(doc('<p id="a" class="ok">x</p><p id="b">y</p><p id="c" hidden>z</p><div id="d" class="ok"></div>'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      axe.configure({
        checks: [{
          id: 'has-ok',
          evaluate(this: { data(d: unknown): void }, node: Element) { this.data({ id: node.id }); return node.classList.contains('ok'); },
          metadata: { impact: 'minor', messages: { pass: 'fine ${data.id}', fail: 'missing on ${data.id}' } },
        }],
        rules: [{ id: 'p-ok', selector: 'p', any: ['has-ok'], tags: ['custom'], matches: (n: Element) => n.id !== 'z', metadata: { help: 'P needs ok' } }],
      });
      const r = (await axe.run({ runOnly: ['p-ok'] })) as R;
      const v = r.violations[0] as R['violations'][number];
      return { ids: r.violations.map((x) => x.id), targets: v.nodes.map((n) => n.target),
        message: v.nodes[0]?.any[0]?.message, impact: v.impact, passes: r.passes[0]?.nodes.length, help: v.help };
    });
    expect(out).toEqual({ ids: ['p-ok'], targets: [['#b']], message: 'missing on b', impact: 'minor', passes: 1, help: 'P needs ok' });
  });

  it('supports this.async and relatedNodes, and reports a throwing check as a rule error', async () => {
    const page = await h.open(doc('<label id="l">n</label><input id="i">'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      axe.configure({
        checks: [
          { id: 'later', evaluate(this: { async(): (v: boolean) => void; relatedNodes(n: Element[]): void }) {
            const done = this.async(); this.relatedNodes([document.getElementById('l') as Element]); setTimeout(() => done(false), 5);
          } },
          { id: 'boom', evaluate() { throw new Error('kaboom'); } },
        ],
        rules: [{ id: 'r-async', selector: 'input', all: ['later'] }, { id: 'r-boom', selector: 'input', none: ['boom'] }],
      });
      const r = (await axe.run({ runOnly: ['r-async', 'r-boom'] })) as R;
      const a = r.violations.find((x) => x.id === 'r-async');
      const b = r.incomplete.find((x) => x.id === 'r-boom');
      return { related: a?.nodes[0]?.all[0]?.relatedNodes.map((n) => n.target),
        error: b?.error?.message, check: b?.nodes[0]?.none[0]?.id };
    });
    expect(out).toEqual({ related: [['#l']], error: 'kaboom Skipping r-boom rule.', check: 'error-occurred' });
  });

  it('runs a built-in rule whose check list names a custom check', async () => {
    const page = await h.open(doc('<blink id="b">x</blink>'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      axe.configure({ checks: [{ id: 'always-no', evaluate: () => false }], rules: [{ id: 'blink', none: [], all: ['always-no'] }] });
      const r = (await axe.run({ runOnly: ['blink'] })) as R;
      return r.violations.map((x) => [x.id, x.nodes.map((n) => [n.target, n.all.map((c) => c.id)])]);
    });
    expect(out).toEqual([['blink', [[['#b'], ['always-no']]]]]);
  });

  it('applies locale messages by check id and resets them', async () => {
    const page = await h.open(doc('<blink>x</blink>'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      const msg = async (): Promise<string> => ((await axe.run({ runOnly: ['blink'] })) as R).violations[0].nodes[0].none[0].message;
      axe.configure({ locale: { lang: 'xx', checks: { 'is-on-screen': { fail: 'XX visible' } } } });
      const localised = await msg();
      axe.resetLocale();
      return [localised, await msg()];
    });
    expect(out[0]).toBe('XX visible');
    expect(out[1]).not.toBe('XX visible');
  });
});

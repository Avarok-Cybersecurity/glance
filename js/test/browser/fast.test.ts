// The `fast` run option (options-run.md): accepted by run and runPartial/finishRun, rejected when
// not a boolean, and, while fast mode makes no trades, giving exactly the exact-mode results.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, inject, type Harness } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

const BODY = '<img src="a.png"><img src="b.png" alt="b"><a href="#x"></a><blink>x</blink>'
  + '<iframe srcdoc="<html><body><img src=c.png></body></html>"></iframe>';

describe('fast mode', () => {
  it('reports what exact mode reports while it makes no trades', async () => {
    const page = await h.open(doc(BODY));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const strip = (r: Record<string, unknown>): unknown => ({ ...r, timestamp: null, toolOptions: null });
      const exact = strip(await window.axe.run(document) as Record<string, unknown>);
      const fast = await window.axe.run(document, { fast: true }) as Record<string, unknown>;
      return { exact, fast: strip(fast), echoed: (fast.toolOptions as { fast?: unknown }).fast };
    });
    expect(out.fast).toEqual(out.exact);
    expect(out.echoed).toBe(true);
    expect((out.exact as { violations: unknown[] }).violations.length).toBeGreaterThan(0);
  });

  it('rejects a fast option that is not a boolean, in run and runPartial', async () => {
    const page = await h.open(doc(BODY));
    await inject(h, page);
    const errors = await page.evaluate(async () => {
      const msg = async (p: () => Promise<unknown>): Promise<string> => p().then(() => 'resolved', (e: Error) => e.message);
      return [await msg(() => window.axe.run(document, { fast: 'yes' }) as Promise<unknown>), await msg(() => window.axe.runPartial(document, { fast: 1 }))];
    });
    expect(errors).toEqual(['options.fast must be a boolean', 'options.fast must be a boolean']);
  });
});

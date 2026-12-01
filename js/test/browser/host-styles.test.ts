// The host reads computed style one group at a time (schema/styles.json groups) and the
// recorder puts the groups back in transfer order: every element's recorded row must equal the
// browser's getPropertyValue for every property, in STYLE_PROPERTIES order.
import { build } from 'esbuild';
import { resolve } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { STYLE_GROUPS, STYLE_PROPERTIES } from '../../src/generated/styles.js';
import { doc, harness, type Harness } from './page.js';

let h: Harness;
let entry: string;
beforeAll(async () => {
  h = await harness();
  const out = await build({
    entryPoints: [resolve(import.meta.dirname, '../../dev/record-entry.ts')],
    bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
  });
  entry = out.outputFiles[0]?.text ?? '';
});
afterAll(async () => { await h.close(); });

const BODY = [
  '<p style="color:#123456;font-size:13px;letter-spacing:2px">text',
  ' <a href="#" style="border-bottom:1px solid red;outline:2px dotted blue;z-index:3;position:relative">link</a></p>',
  '<div style="display:inline-block;overflow:hidden;width:10px;height:7px;opacity:0.5;float:left"></div>',
].join('');

describe('host style groups', () => {
  it('cover every property exactly once', () => {
    expect([...STYLE_GROUPS.flat()].sort()).toEqual([...STYLE_PROPERTIES].sort());
  });

  it('recorded rows equal getPropertyValue for every property, in transfer order', async () => {
    const page = await h.open(doc(BODY));
    await page.evaluate(entry);
    const { got, want } = await page.evaluate((names) => {
      const rec = JSON.parse((window as unknown as { __glanceRecord: () => string }).__glanceRecord()) as {
        host: { styles: Record<string, string[]> };
      };
      const els = [...document.querySelectorAll('*')];
      const want = els.map((e) => {
        const cs = getComputedStyle(e);
        return names.map((n) => cs.getPropertyValue(n));
      });
      return { got: Object.values(rec.host.styles), want };
    }, [...STYLE_PROPERTIES]);
    expect(got.length).toBe(want.length);
    expect(got).toEqual(want);
    expect(new Set(want.map((r) => r.join('|'))).size).toBeGreaterThan(3);
  });
});

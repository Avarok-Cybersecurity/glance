import { describe, expect, it } from 'vitest';
import { UNDEFINED_KEY, restoreUndefined } from '../src/api/undefined.js';

describe('restoreUndefined', () => {
  it('turns markers into present keys without a value, keeping key order', () => {
    const out = restoreUndefined({ fgColor: { [UNDEFINED_KEY]: true }, contrastRatio: 0, messageKey: null }) as Record<string, unknown>;
    expect(Object.keys(out)).toEqual(['fgColor', 'contrastRatio', 'messageKey']);
    expect('fgColor' in out).toBe(true);
    expect(out.fgColor).toBeUndefined();
    expect(out.messageKey).toBeNull();
  });

  it('restores markers at any depth and inside arrays', () => {
    expect(restoreUndefined([{ a: [{ [UNDEFINED_KEY]: true }] }])).toEqual([{ a: [undefined] }]);
  });

  it('leaves look-alikes alone', () => {
    const lookAlikes = [{ [UNDEFINED_KEY]: false }, { [UNDEFINED_KEY]: true, other: 1 }, 'x', 3, null];
    for (const v of lookAlikes) expect(restoreUndefined(v)).toEqual(v);
  });
});

// Snapshot values are stored in pieces under the row limit and read back whole.
import { describe, expect, it } from 'vitest';
import { chunk, CHUNK_BYTES } from '../../../src/worker/chunk.js';

const join = (parts: Uint8Array[]): number[] => parts.flatMap((p) => [...p]);

describe('chunk', () => {
  it('splits into pieces of at most the size, in order, losing nothing', () => {
    const bytes = Uint8Array.from({ length: 10 }, (_, i) => i);
    const parts = chunk(bytes, 4);
    expect(parts.map((p) => p.length)).toEqual([4, 4, 2]);
    expect(join(parts)).toEqual([...bytes]);
    expect(chunk(bytes, 10).length).toBe(1);
    expect(chunk(bytes, 5).map((p) => p.length)).toEqual([5, 5]);
  });

  it('keeps an empty value as one empty piece, so it can be stored and read back', () => {
    expect(chunk(new Uint8Array(0), 4).map((p) => p.length)).toEqual([0]);
  });

  it('stays under the 2 MB row limit, and refuses a size that is not a positive integer', () => {
    expect(CHUNK_BYTES).toBeLessThan(2_000_000);
    expect(chunk(new Uint8Array(CHUNK_BYTES * 2 + 1), CHUNK_BYTES).map((p) => p.length)).toEqual([CHUNK_BYTES, CHUNK_BYTES, 1]);
    for (const bad of [0, -1, 1.5, Number.NaN]) expect(() => chunk(new Uint8Array(3), bad)).toThrow(/positive integer/);
  });
});

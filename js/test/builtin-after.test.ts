import { describe, expect, it } from 'vitest';
import { BUILTIN_AFTER } from '../src/frames/builtin-after.js';
import type { AfterResult } from '../src/api/custom-types.js';

const spec = (sel: string[]) => ({ selector: sel, source: '', xpath: [], ancestry: [], nodeIndexes: [], fromFrame: sel.length > 1 });
const result = (title: string, sel: string[]): AfterResult => ({ id: 'unique-frame-title', data: title, result: false, relatedNodes: [], node: spec(sel) });

describe('built-in after steps', () => {
  it('unique-frame-title: frames sharing a title, in any frame, cannot be told apart', () => {
    const after = BUILTIN_AFTER.get('unique-frame-title');
    if (after === undefined) throw new Error('missing');
    const rs = [result('a', ['#x']), result('b', ['#y']), result('a', ['#f', '#z'])];
    const kept = after(rs, null) as AfterResult[];
    expect(kept).toHaveLength(3);
    expect(kept.map((r) => r.result)).toEqual([undefined, false, undefined]);
  });

  it('header-present: a heading in any document of the page counts for all of them', () => {
    const after = BUILTIN_AFTER.get('header-present');
    if (after === undefined) throw new Error('missing');
    const header = (r: boolean, sel: string[]): AfterResult => ({ id: 'header-present', data: null, result: r, relatedNodes: [], node: spec(sel) });
    const one = after([header(false, ['html']), header(true, ['iframe', 'html'])], null) as AfterResult[];
    expect(one.map((r) => r.result)).toEqual([true, true]);
    const none = after([header(false, ['html']), header(false, ['iframe', 'html'])], null) as AfterResult[];
    expect(none.map((r) => r.result)).toEqual([false, false]);
  });

  it('has no after step for other checks', () => {
    expect(BUILTIN_AFTER.has('non-empty-title')).toBe(false);
  });
});

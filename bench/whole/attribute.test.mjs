// Attribution by the outermost phase frame: a rule's helper time counts toward the rule, a
// collector's native calls toward the collector, and unknown frames inherit from their caller.
import { describe, expect, it } from 'vitest';
import { attribute, moduleMap } from './attribute.mjs';

const BUNDLE = ['(() => {', '  // js/src/collector/walk.ts', '  function walk() {}', '  // js/src/api/run.ts', '  function run() {}', '})();'].join('\n');
const URL = 'http://x/glance.js';
const js = (fn, line) => ({ functionName: fn, url: URL, lineNumber: line });
const wasm = (fn) => ({ functionName: fn, url: 'wasm://wasm/abc', lineNumber: 0 });
const native = (fn) => ({ functionName: fn, url: '', lineNumber: 0 });

describe('attribute', () => {
  it('maps bundle lines to modules', () => {
    const at = moduleMap(BUNDLE);
    expect(at(2)).toBe('js/src/collector/walk.ts');
    expect(at(4)).toBe('js/src/api/run.ts');
    expect(at(0)).toBeUndefined();
  });
  it('charges each sample to the outermost phase on its stack', () => {
    const nodes = [
      { id: 1, callFrame: js('run', 4), children: [2, 4] },
      { id: 2, callFrame: js('walk', 2), children: [3] },
      { id: 3, callFrame: native('getComputedStyle'), children: [] },
      { id: 4, callFrame: wasm('glance_a11y[0123456789abcdef]::rules::color::link_in_text_block::evaluate'), children: [5] },
      { id: 5, callFrame: wasm('glance_a11y[0123456789abcdef]::facts::colors::blend'), children: [] },
    ];
    const profile = { nodes, samples: [3, 5, 5, 1], timeDeltas: [0, 1000, 2000, 2000, 500] };
    const r = attribute(profile, BUNDLE, URL, ['link-in-text-block', 'color-contrast']);
    expect(r.categories).toEqual({ collector: 1, 'rule link-in-text-block': 4, 'other (api, browser)': 0.5 });
    expect(r.total).toBe(5.5);
    expect(r.self['glance_a11y::facts::colors::blend [wasm]']).toBe(4);
  });
});

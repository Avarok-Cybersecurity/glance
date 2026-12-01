// The collector's one internals reader (docs/spec/integration-fixtures.md §6(a), api-frames.md
// § externalAPIs). Justified mock: the reader only reads properties of elements, of their
// internals and of the window, so plain objects stand in for them here; the real DOM path
// (attachInternals, private fields, custom elements) is covered in Chromium by
// js/test/browser/internals.test.ts and the differential cases.
import { describe, expect, it } from 'vitest';
import { ariaName, internalsReader } from '../src/collector/internals.js';

const internals = (values: Record<string, unknown>): object =>
  Object.assign(Object.create({ [Symbol.toStringTag]: 'ElementInternals' }) as object, values);

interface FakeEl { localName: string; [k: string | symbol]: unknown }
const el = (localName: string, extra: Record<string | symbol, unknown> = {}): Element =>
  ({ localName, ...extra }) as FakeEl as unknown as Element;

const docOf = (win: Record<string, unknown> = {}, found: Record<string, Element> = {}): Document =>
  ({ defaultView: win, querySelectorAll: (s: string) => (found[s] === undefined ? [] : [found[s]]) }) as unknown as Document;

describe('ariaName', () => {
  it('maps string ARIAMixin properties to attribute names and refuses the rest', () => {
    expect(ariaName('ariaChecked')).toBe('aria-checked');
    expect(ariaName('ariaColIndexText')).toBe('aria-colindextext');
    expect(ariaName('ariaAutoComplete')).toBe('aria-autocomplete');
    expect(ariaName('ariaControlsElements')).toBeNull();
    expect(ariaName('ariaActiveDescendantElement')).toBeNull();
    expect(ariaName('aria')).toBeNull();
    expect(ariaName('role')).toBeNull();
    expect(ariaName('arialabel')).toBeNull();
  });
});

describe('community protocol', () => {
  const i = internals({ role: 'listitem', ariaChecked: 'true', ariaLabel: null, ariaLevel: '4' });
  const expected = [['role', 'listitem'], ['aria-checked', 'true'], ['aria-level', '4']];

  it('reads the internals from each place a page may expose them', () => {
    const map = new WeakMap<object, object>();
    const weak = el('x-weak');
    map.set(weak, i);
    const read = internalsReader(docOf({ _elementInternals: map }), null);
    expect(read(weak)).toEqual(expected);
    for (const key of ['_internals', 'internals', 'internals_']) {
      expect(read(el('x-a', { [key]: i }))).toEqual(expected);
    }
    for (const sym of [Symbol('internals'), Symbol('privateInternals'), Symbol.for('internals')]) {
      expect(read(el('x-a', { [sym]: i }))).toEqual(expected);
    }
    const inherited = Object.create({ internals: i }) as FakeEl;
    inherited.localName = 'x-b';
    expect(read(inherited as unknown as Element)).toEqual(expected);
  });

  it('ignores other objects, other symbols and elements that cannot have internals', () => {
    const read = internalsReader(docOf(), null);
    expect(read(el('x-a', { internals: { role: 'button' } }))).toEqual([]);
    expect(read(el('x-a', { [Symbol('other')]: i }))).toEqual([]);
    expect(read(el('div', { _internals: i }))).toEqual([]);
    expect(read(el('x-a'))).toEqual([]);
  });
});

describe('externalAPIs data', () => {
  it('is trusted alone, applies to any element, and resolves ancestry in this window', () => {
    const div = el('div');
    const exposed = el('x-a', { _internals: internals({ role: 'button' }) });
    const doc = docOf({}, { '#d': div, '#x': exposed });
    const read = internalsReader(doc, [
      { ancestry: ['#d'], internals: { role: 'checkbox', ariaChecked: 'mixed', ariaControlsElements: { type: 'NodeList', value: ['#x'] } } },
      { ancestry: ['#frame', '#inside'], internals: { role: 'menu' } },
      { ancestry: ['#missing'], internals: { role: 'menu' } },
    ]);
    expect(read(div)).toEqual([['role', 'checkbox'], ['aria-checked', 'mixed']]);
    expect(read(exposed)).toEqual([]);
  });

  it('rejects an entry without ancestry or internals', () => {
    expect(() => internalsReader(docOf(), [{ ancestry: ['#d'] } as never])).toThrow(TypeError);
  });
});

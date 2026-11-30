// The one reader of ElementInternals ARIA semantics (docs/spec/integration-fixtures.md §6(a),
// api-frames.md § externalAPIs). The platform does not let an engine reach an element's
// internals, so a page exposes them: a global WeakMap `_elementInternals`, a property
// `_internals`, `internals` or `internals_` (own or inherited), or a symbol described
// `internals` or `privateInternals`. Internals kept in a private field stay invisible. When a
// harness supplies `axe.externalAPIs({ getElementInternals })`, that data alone is used, for
// any element it names. Output: `role` and ARIA attribute names with string values.
import { shadowSelect } from '../utils/shadow-select.js';

export interface ElementInternalsEntry { ancestry: unknown; internals: { role?: unknown; [prop: string]: unknown } }
export type InternalsPairs = Array<readonly [string, string]>;
export type ReadInternals = (el: Element) => InternalsPairs;

const PROPERTIES = ['_internals', 'internals', 'internals_'] as const;
const SYMBOLS = new Set(['internals', 'privateInternals']);
const ARIA_PROP = /^aria[A-Z][A-Za-z]*$/;

/** The attribute an ARIAMixin string property reflects (`ariaChecked` -> `aria-checked`);
 * null for element-reference properties and anything else. */
export function ariaName(prop: string): string | null {
  if (!ARIA_PROP.test(prop) || /Elements?$/.test(prop)) return null;
  return `aria-${prop.slice(4).toLowerCase()}`;
}

/** `role` first, then every string-valued ARIA property, over the prototype chain. */
function pairsOf(source: object): InternalsPairs {
  const values = source as Record<string, unknown>;
  const out: InternalsPairs = [];
  if (typeof values.role === 'string') out.push(['role', values.role]);
  const seen = new Set<string>();
  for (let o: object | null = source; o !== null && o !== Object.prototype; o = Object.getPrototypeOf(o) as object | null) {
    for (const prop of Object.getOwnPropertyNames(o)) {
      const name = ariaName(prop);
      if (name === null || seen.has(prop)) continue;
      seen.add(prop);
      const v = values[prop];
      if (typeof v === 'string') out.push([name, v]);
    }
  }
  return out;
}

const isInternals = (v: unknown): v is object =>
  typeof v === 'object' && v !== null && Object.prototype.toString.call(v) === '[object ElementInternals]';

function fromSymbols(el: Element): object | null {
  for (let o: object | null = el; o !== null; o = Object.getPrototypeOf(o) as object | null) {
    for (const s of Object.getOwnPropertySymbols(o)) {
      if (s.description === undefined || !SYMBOLS.has(s.description)) continue;
      const v: unknown = Reflect.get(el, s);
      if (isInternals(v)) return v;
    }
  }
  return null;
}

/** The internals a page exposes for `el`. Only autonomous custom elements (names with a
 * hyphen) can attach internals, so other elements are not looked at. */
function exposed(map: WeakMap<object, unknown> | null, el: Element): object | null {
  if (!el.localName.includes('-')) return null;
  const weak = map === null ? undefined : WeakMap.prototype.get.call(map, el);
  if (isInternals(weak)) return weak;
  for (const key of PROPERTIES) {
    const v: unknown = Reflect.get(el, key);
    if (isInternals(v)) return v;
  }
  return fromSymbols(el);
}

function pageWeakMap(doc: Document): WeakMap<object, unknown> | null {
  const v: unknown = doc.defaultView === null ? undefined : Reflect.get(doc.defaultView, '_elementInternals');
  return Object.prototype.toString.call(v) === '[object WeakMap]' ? (v as WeakMap<object, unknown>) : null;
}

/** The element an entry names in this window; null for another frame's element or none. */
function target(doc: Document, entry: ElementInternalsEntry): Element | null {
  const levels: unknown[] = Array.isArray(entry.ancestry) ? entry.ancestry : [entry.ancestry];
  return levels.length === 1 ? shadowSelect(doc, levels[0]) : null;
}

function fromExternal(doc: Document, entries: readonly ElementInternalsEntry[]): ReadInternals {
  const byElement = new Map<Element, InternalsPairs>();
  for (const e of entries) {
    if (typeof e !== 'object' || e === null || e.ancestry === undefined || typeof e.internals !== 'object' || e.internals === null) {
      throw new TypeError('glance: getElementInternals must resolve to [{ ancestry, internals }]');
    }
    const el = target(doc, e);
    if (el !== null) byElement.set(el, pairsOf(e.internals));
  }
  return (el) => byElement.get(el) ?? [];
}

/** The reader for one walk of `doc`: the externalAPIs answer when one was given, else the
 * community protocol. */
export function internalsReader(doc: Document, external: readonly ElementInternalsEntry[] | null): ReadInternals {
  if (external !== null) return fromExternal(doc, external);
  const map = pageWeakMap(doc);
  return (el) => {
    const i = exposed(map, el);
    return i === null ? [] : pairsOf(i);
  };
}

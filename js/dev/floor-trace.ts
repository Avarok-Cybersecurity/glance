// Dev-only (bench/whole/floor.mjs): records which browser reads a glance run makes, by wrapping
// the page's read APIs before glance is injected, so the floor replays exactly those reads.
// Never part of dist/glance.js.

/** One element's computed-style reads: the pseudo-element and the properties read. */
export interface StyleRead { el: Element; pseudo: string | null; props: Set<string> }

export interface Trace {
  styles: StyleRead[];
  boxes: Set<Element>;
  clientRects: Set<Element>;
  textRects: Set<Text>;
  hits: { root: Document | ShadowRoot; x: number; y: number }[];
  scroll: Set<Element>;
  uninstall: () => void;
}

const SCROLL = ['clientWidth', 'clientHeight', 'scrollWidth', 'scrollHeight', 'scrollLeft', 'scrollTop'] as const;

type Restore = () => void;

function wrapMethod<T extends object>(proto: T, name: string, before: (self: unknown, args: unknown[]) => void): Restore {
  const target = proto as Record<string, unknown>;
  const orig = target[name];
  if (typeof orig !== 'function') throw new Error(`floor trace: ${name} is not a method`);
  target[name] = function wrapped(this: unknown, ...args: unknown[]): unknown {
    before(this, args);
    return (orig as (...a: unknown[]) => unknown).apply(this, args);
  };
  return () => { target[name] = orig; };
}

function wrapGetter(proto: object, name: string, before: (self: unknown) => void): Restore {
  const d = Object.getOwnPropertyDescriptor(proto, name);
  const get = d?.get;
  if (d === undefined || get === undefined) throw new Error(`floor trace: ${name} has no getter`);
  Object.defineProperty(proto, name, { ...d, get(this: unknown) { before(this); return get.call(this); } });
  return () => { Object.defineProperty(proto, name, d); };
}

export function installTrace(win: Window): Trace {
  const byEl = new Map<Element, Map<string | null, StyleRead>>();
  const owner = new WeakMap<CSSStyleDeclaration, StyleRead>();
  const t: Trace = {
    styles: [], boxes: new Set(), clientRects: new Set(), textRects: new Set(), hits: [], scroll: new Set(),
    uninstall: () => undefined,
  };
  const origGcs = win.getComputedStyle;
  win.getComputedStyle = (el: Element, pseudo?: string | null): CSSStyleDeclaration => {
    const p = pseudo === undefined || pseudo === null || pseudo === '' ? null : pseudo;
    const cs = origGcs.call(win, el, p);
    let m = byEl.get(el);
    if (m === undefined) byEl.set(el, (m = new Map()));
    let read = m.get(p);
    if (read === undefined) {
      read = { el, pseudo: p, props: new Set() };
      m.set(p, read);
      t.styles.push(read);
    }
    owner.set(cs, read);
    return cs;
  };
  const restores: Restore[] = [
    () => { win.getComputedStyle = origGcs; },
    wrapMethod(CSSStyleDeclaration.prototype, 'getPropertyValue', (self, args) => {
      owner.get(self as CSSStyleDeclaration)?.props.add(String(args[0]));
    }),
    wrapMethod(Element.prototype, 'getBoundingClientRect', (self) => { t.boxes.add(self as Element); }),
    wrapMethod(Element.prototype, 'getClientRects', (self) => { t.clientRects.add(self as Element); }),
    wrapMethod(Range.prototype, 'getClientRects', (self) => {
      const r = self as Range;
      if (r.startContainer === r.endContainer && r.startContainer.nodeType === Node.TEXT_NODE) t.textRects.add(r.startContainer as Text);
    }),
    wrapMethod(Document.prototype, 'elementsFromPoint', (self, a) => { t.hits.push({ root: self as Document, x: Number(a[0]), y: Number(a[1]) }); }),
    wrapMethod(ShadowRoot.prototype, 'elementsFromPoint', (self, a) => { t.hits.push({ root: self as ShadowRoot, x: Number(a[0]), y: Number(a[1]) }); }),
    ...SCROLL.map((name) => wrapGetter(Element.prototype, name, (self) => { t.scroll.add(self as Element); })),
  ];
  t.uninstall = () => { for (const r of restores.reverse()) r(); };
  return t;
}

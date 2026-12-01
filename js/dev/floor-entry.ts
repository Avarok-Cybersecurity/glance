// Dev-only bundle entry (bench/whole/floor.mjs): the per-page floor, the cost of the browser
// reads a glance run cannot avoid plus one copy of the snapshot across the wasm boundary, with
// no rule logic. trace() before glance runs records its reads; plan() maps them to snapshot
// rows; replay(plan) on a fresh page walks, packs, copies, and makes each recorded read once.
// Never part of dist/glance.js.
import { resolveContext } from '../src/collector/context.js';
import { internalsReader } from '../src/collector/internals.js';
import { pack } from '../src/collector/pack.js';
import { collect, type Collected } from '../src/collector/walk.js';
import { STYLE_SEPARATOR } from '../src/host/host.js';
import { installTrace, type Trace } from './floor-trace.js';

/** Snapshot rows to read, by kind; a hit's root is -1 for the document, else its host's row. */
export interface Plan {
  count: number;
  styles: [number, string | null, string[]][];
  boxes: number[];
  clientRects: number[];
  textRects: number[];
  hits: [number, number, number][];
  scroll: number[];
  unmapped: number;
}

export interface FloorTimes { walk: number; boundary: number; styles: number; layout: number; total: number; bytes: number }

function walk(): Collected {
  return collect(document, resolveContext(document, document).sets, internalsReader(document, null));
}

let trace: Trace | null = null;

function plan(): Plan {
  if (trace === null) throw new Error('floor: plan() before trace()');
  const t = trace;
  t.uninstall();
  const c = walk();
  let unmapped = 0;
  const row = (n: Node): number | undefined => {
    const r = c.rows.get(n);
    if (r === undefined) unmapped++;
    return r;
  };
  const rows = (s: Iterable<Node>): number[] => [...s].flatMap((n) => { const r = row(n); return r === undefined ? [] : [r]; });
  const p: Plan = {
    count: c.nodes.length,
    styles: t.styles.flatMap((s) => { const r = row(s.el); return r === undefined ? [] : [[r, s.pseudo, [...s.props]] as [number, string | null, string[]]]; }),
    boxes: rows(t.boxes), clientRects: rows(t.clientRects), textRects: rows(t.textRects), scroll: rows(t.scroll),
    hits: [], unmapped: 0,
  };
  const seen = new Set<string>();
  for (const h of t.hits) {
    const host = h.root instanceof ShadowRoot ? row(h.root.host) : -1;
    const key = `${host},${h.x},${h.y}`;
    if (host === undefined || seen.has(key)) continue;
    seen.add(key);
    p.hits.push([host, h.x, h.y]);
  }
  p.unmapped = unmapped;
  trace = null;
  return p;
}

/** A scratch wasm memory: what crosses into the core is copied into it, as the bindings do. */
class Boundary {
  private mem = new WebAssembly.Memory({ initial: 1 });
  private enc = new TextEncoder();
  private bytes(n: number): Uint8Array {
    const have = this.mem.buffer.byteLength;
    if (n > have) this.mem.grow(Math.ceil((n - have) / 65536));
    return new Uint8Array(this.mem.buffer, 0, n);
  }
  copy(b: Uint8Array): void { this.bytes(b.length).set(b); }
  string(s: string): void { this.enc.encodeInto(s, this.bytes(s.length * 3)); }
  numbers(xs: readonly number[]): void { new Float64Array(this.bytes(xs.length * 8).buffer, 0, xs.length).set(xs); }
}

function replay(p: Plan): FloorTimes {
  const b = new Boundary();
  const t0 = performance.now();
  const c = walk();
  if (c.nodes.length !== p.count) throw new Error(`floor: ${c.nodes.length} rows, the plan has ${p.count}`);
  const t1 = performance.now();
  const packed = pack(c.tables, c.strings);
  b.copy(packed);
  const t2 = performance.now();
  const el = (r: number): Element => c.nodes[r] as Element;
  for (const [r, pseudo, props] of p.styles) {
    const cs = getComputedStyle(el(r), pseudo);
    b.string((props.length === 0 ? ['display'] : props).map((name) => cs.getPropertyValue(name)).join(STYLE_SEPARATOR));
  }
  const t3 = performance.now();
  const rects = (l: DOMRectList | DOMRect[]): number[] => Array.from(l).flatMap((x) => [x.x, x.y, x.width, x.height]);
  for (const r of p.boxes) b.numbers(rects([el(r).getBoundingClientRect()]));
  for (const r of p.clientRects) b.numbers(rects(el(r).getClientRects()));
  for (const r of p.textRects) {
    const range = document.createRange();
    range.selectNodeContents(c.nodes[r] as Node);
    b.numbers(rects(range.getClientRects()));
  }
  for (const r of p.scroll) {
    const e = el(r);
    b.numbers([e.clientWidth, e.clientHeight, e.scrollWidth, e.scrollHeight, e.scrollLeft, e.scrollTop]);
  }
  for (const [host, x, y] of p.hits) {
    const root: Document | ShadowRoot | null = host === -1 ? document : el(host).shadowRoot;
    if (root === null) throw new Error('floor: a hit in a closed or missing shadow root');
    b.numbers(root.elementsFromPoint(x, y).map((e) => c.rows.get(e) ?? -1));
  }
  const t4 = performance.now();
  return { walk: t1 - t0, boundary: t2 - t1, styles: t3 - t2, layout: t4 - t3, total: t4 - t0, bytes: packed.length };
}

(window as unknown as { __glanceFloor: object }).__glanceFloor = {
  trace: (): void => { trace = installTrace(window); },
  plan,
  replay,
};

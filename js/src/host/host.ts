// The JS side of the core's Host trait (crates/glance-a11y/src/host.rs). The wasm bindings call
// these methods by name; each reads the live page for one row of the snapshot.
import { STYLE_PROPERTIES } from '../generated/styles.js';

/** Separator between style values; must match crates/glance-wasm/src/convert.rs. */
export const STYLE_SEPARATOR = '\u001f';
const PSEUDO: readonly (string | null)[] = [null, '::before', '::after'];

export class PageHost {
  constructor(
    private readonly win: Window,
    private readonly nodes: readonly Node[],
    private readonly rows: WeakMap<Node, number>,
  ) {}

  private element(row: number): Element {
    const n = this.nodes[row];
    if (n === undefined || n.nodeType !== Node.ELEMENT_NODE) {
      throw new Error(`glance host: row ${row} is not an element`);
    }
    return n as Element;
  }

  styles(row: number, pseudo: number): string {
    const p = PSEUDO[pseudo];
    if (p === undefined) throw new Error(`glance host: unknown pseudo ${pseudo}`);
    const cs = this.win.getComputedStyle(this.element(row), p);
    return STYLE_PROPERTIES.map((name) => cs.getPropertyValue(name)).join(STYLE_SEPARATOR);
  }

  borderBox(row: number): number[] {
    const r = this.element(row).getBoundingClientRect();
    return [r.x, r.y, r.width, r.height];
  }

  clientRects(row: number): number[] {
    return Array.from(this.element(row).getClientRects()).flatMap((r) => [r.x, r.y, r.width, r.height]);
  }

  textRects(row: number): number[] {
    const n = this.nodes[row];
    if (n === undefined || n.nodeType !== Node.TEXT_NODE) throw new Error(`glance host: row ${row} is not text`);
    const range = this.win.document.createRange();
    range.selectNodeContents(n);
    return Array.from(range.getClientRects()).flatMap((r) => [r.x, r.y, r.width, r.height]);
  }

  elementsFromPoint(x: number, y: number): number[] {
    return this.win.document.elementsFromPoint(x, y).flatMap((el) => {
      const row = this.rows.get(el);
      return row === undefined ? [] : [row];
    });
  }

  scroll(row: number): number[] {
    const e = this.element(row);
    return [e.clientWidth, e.clientHeight, e.scrollWidth, e.scrollHeight, e.scrollLeft, e.scrollTop];
  }

  inlineStyle(row: number): string {
    const el = this.element(row);
    const style = (el as HTMLElement | SVGElement).style as CSSStyleDeclaration | undefined;
    if (style === undefined) return '';
    const out: string[] = [];
    for (let i = 0; i < style.length; i++) {
      const name = style.item(i);
      out.push(name, style.getPropertyValue(name), style.getPropertyPriority(name));
    }
    return out.join(STYLE_SEPARATOR);
  }

  viewport(): number[] {
    return [this.win.innerWidth, this.win.innerHeight, this.win.scrollX, this.win.scrollY];
  }
}

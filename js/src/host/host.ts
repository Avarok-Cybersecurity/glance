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

  pseudoContent(row: number, pseudo: number): string {
    const p = PSEUDO[pseudo];
    if (p === undefined || p === null) throw new Error(`glance host: not a pseudo-element ${pseudo}`);
    return this.win.getComputedStyle(this.element(row), p).getPropertyValue('content');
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

  /** The document's hit list with each open shadow root's own hits placed just above its host
   * (the document alone sees only the host). */
  elementsFromPoint(x: number, y: number): number[] {
    const out: number[] = [];
    const seen = new Set<Element>();
    const visit = (root: Document | ShadowRoot): void => {
      for (const el of root.elementsFromPoint(x, y)) {
        if (seen.has(el) || (root !== this.win.document && el.getRootNode() !== root)) continue;
        seen.add(el);
        if (el.shadowRoot !== null) visit(el.shadowRoot);
        const row = this.rows.get(el);
        if (row !== undefined) out.push(row);
      }
    };
    visit(this.win.document);
    return out;
  }

  scroll(row: number): number[] {
    const e = this.element(row);
    return [e.clientWidth, e.clientHeight, e.scrollWidth, e.scrollHeight, e.scrollLeft, e.scrollTop];
  }

  /** `duration`, `paused` (0/1) and `currentSrc` of a media element, joined like styles. */
  media(row: number): string {
    const el = this.element(row);
    if (el.localName !== 'audio' && el.localName !== 'video') throw new Error(`glance host: row ${row} is not a media element`);
    const e = el as HTMLMediaElement;
    return [String(e.duration), e.paused ? '1' : '0', e.currentSrc].join(STYLE_SEPARATOR);
  }

  viewport(): number[] {
    return [this.win.innerWidth, this.win.innerHeight, this.win.scrollX, this.win.scrollY];
  }
}

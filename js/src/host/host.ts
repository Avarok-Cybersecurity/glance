// The JS side of the core's Host trait (crates/glance-a11y/src/host.rs). The wasm bindings call
// these methods by name; each reads the live page for one row of the snapshot.
import { pseudoOwners } from './pseudo-owners.js';
import { STYLE_GROUPS } from '../generated/styles.js';

/** Separator between style values; must match crates/glance-wasm/src/convert.rs. */
export const STYLE_SEPARATOR = '\u001f';
const PSEUDO: readonly (string | null)[] = [null, '::before', '::after'];

export class PageHost {
  /** Per row and pseudo, the live computed style, fetched once: the core reads it a group at a time. */
  private readonly computed: (CSSStyleDeclaration | undefined)[];

  constructor(
    private readonly win: Window,
    private readonly nodes: readonly Node[],
    private readonly rows: WeakMap<Node, number>,
  ) {
    this.computed = new Array<CSSStyleDeclaration | undefined>(nodes.length * PSEUDO.length);
  }

  private element(row: number): Element {
    const n = this.nodes[row];
    if (n === undefined || n.nodeType !== Node.ELEMENT_NODE) {
      throw new Error(`glance host: row ${row} is not an element`);
    }
    return n as Element;
  }

  private style(row: number, pseudo: number): CSSStyleDeclaration {
    const p = PSEUDO[pseudo];
    if (p === undefined) throw new Error(`glance host: unknown pseudo ${pseudo}`);
    const key = row * PSEUDO.length + pseudo;
    let cs = this.computed[key];
    if (cs === undefined) {
      cs = this.win.getComputedStyle(this.element(row), p);
      this.computed[key] = cs;
    }
    return cs;
  }

  /** One group of properties (schema/styles.json groups), values joined in the group's order. */
  styles(row: number, pseudo: number, group: number): string {
    const names = STYLE_GROUPS[group];
    if (names === undefined) throw new Error(`glance host: unknown style group ${group}`);
    const cs = this.style(row, pseudo);
    return names.map((name) => cs.getPropertyValue(name)).join(STYLE_SEPARATOR);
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

  /**
   * Style sheets of the document and of every open shadow root in the snapshot, as JSON
   * `{readable, unreadable, mediaRules: [[scope, context[], selector, cssText], …]}`. `scope` is
   * the shadow host's row (-1 for the document); `context` lists the preludes of the grouping
   * rules around the style rule (`@media …`, `@supports …`, `@import …`), outermost first.
   */
  styleSheets(): string {
    let readable = 0;
    let unreadable = 0;
    const mediaRules: [number, string[], string, string][] = [];
    const visit = (scope: number, list: CSSRuleList, context: string[]): void => {
      for (const rule of Array.from(list)) {
        if (rule.type === CSSRule.STYLE_RULE) {
          const st = rule as CSSStyleRule;
          if (context.length > 0) mediaRules.push([scope, context, st.selectorText, st.style.cssText]);
        } else if (rule.type === CSSRule.MEDIA_RULE) {
          const m = rule as CSSMediaRule;
          visit(scope, m.cssRules, [...context, `@media ${m.media.mediaText}`]);
        } else if (rule.type === CSSRule.IMPORT_RULE) {
          const imp = rule as CSSImportRule;
          if (imp.styleSheet !== null) sheet(scope, imp.styleSheet, [...context, `@import ${imp.media.mediaText}`]);
        } else if ('cssRules' in rule) {
          const prelude = rule.cssText.slice(0, Math.max(0, rule.cssText.indexOf('{'))).trim();
          visit(scope, (rule as CSSGroupingRule).cssRules, [...context, prelude]);
        }
      }
    };
    const sheet = (scope: number, s: CSSStyleSheet, context: string[]): void => {
      let rules: CSSRuleList;
      try {
        rules = s.cssRules;
      } catch {
        unreadable++;
        return;
      }
      readable++;
      visit(scope, rules, context);
    };
    const root = (scope: number, r: Document | ShadowRoot): void => {
      for (const s of Array.from(r.styleSheets)) sheet(scope, s, []);
      for (const link of Array.from(r.querySelectorAll('link[rel~="stylesheet" i]'))) {
        if ((link as HTMLLinkElement).sheet === null) unreadable++;
      }
    };
    root(-1, this.win.document);
    this.nodes.forEach((n, row) => {
      const sr = n.nodeType === Node.ELEMENT_NODE ? (n as Element).shadowRoot : null;
      if (sr !== null) root(row, sr);
    });
    return JSON.stringify({ readable, unreadable, mediaRules });
  }

  /** Per row, 1 where the element may own a positioned `::before`/`::after` (pseudo-owners.ts). */
  pseudoOwners(): Uint8Array | undefined {
    return pseudoOwners(this.win.document, this.nodes, this.rows) ?? undefined;
  }

  /** `querySelectorAll` in the document (`scope` -1) or in the open shadow root of `scope`. */
  selectAll(selector: string, scope: number): number[] {
    const where: ParentNode | null = scope < 0 ? this.win.document : this.element(scope).shadowRoot;
    if (where === null) throw new Error(`glance host: row ${scope} has no open shadow root`);
    return Array.from(where.querySelectorAll(selector)).flatMap((el) => {
      const row = this.rows.get(el);
      return row === undefined ? [] : [row];
    });
  }

  /** `duration`, `paused` (0/1) and `currentSrc` of a media element, joined like styles. */
  media(row: number): string {
    const el = this.element(row);
    if (el.localName !== 'audio' && el.localName !== 'video') throw new Error(`glance host: row ${row} is not a media element`);
    const e = el as HTMLMediaElement;
    return [String(e.duration), e.paused ? '1' : '0', e.currentSrc].join(STYLE_SEPARATOR);
  }

  /** The DOM `href` of an HTML `<a>` (its attribute resolved against the base URL). */
  linkUrl(row: number): string {
    const el = this.element(row);
    if (el.localName !== 'a' || el.namespaceURI !== 'http://www.w3.org/1999/xhtml') {
      throw new Error(`glance host: row ${row} is not an <a>`);
    }
    return (el as HTMLAnchorElement).href;
  }

  viewport(): number[] {
    return [this.win.innerWidth, this.win.innerHeight, this.win.scrollX, this.win.scrollY];
  }
}

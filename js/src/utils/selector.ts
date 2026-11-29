// The selector subset axe.utils.querySelectorAll matches over the flattened tree (api-utils.md):
// type, universal, id, class, attribute (presence, =, ^=, $=, *=), :not(), and the descendant
// and child combinators, in comma lists. Anything else throws rather than matching wrongly.
import type { VirtualNode } from './vnode.js';

type AttrTest = { name: string; op: '' | '=' | '^=' | '$=' | '*='; value: string };

interface Compound {
  tag: string | null;
  ids: string[];
  classes: string[];
  attrs: AttrTest[];
  nots: Complex[][];
}

/** Compounds right to left, each with the combinator that joins it to the next one left. */
type Complex = { compound: Compound; combinator: ' ' | '>' | null }[];

class Parser {
  private i = 0;
  constructor(private readonly s: string) {}

  private fail(): never {
    throw new Error(`glance: unsupported selector "${this.s}" (at ${this.i})`);
  }

  private ws(): boolean {
    const start = this.i;
    while (this.i < this.s.length && /\s/.test(this.s[this.i] as string)) this.i++;
    return this.i > start;
  }

  private ident(): string {
    const m = /^(?:\\.|[\w-]|[^\x00-\x7f])+/.exec(this.s.slice(this.i));
    if (m === null) this.fail();
    this.i += m[0].length;
    return m[0].replace(/\\(.)/g, '$1');
  }

  private value(): string {
    const q = this.s[this.i];
    if (q === '"' || q === "'") {
      const end = this.s.indexOf(q, this.i + 1);
      if (end < 0) this.fail();
      const v = this.s.slice(this.i + 1, end);
      this.i = end + 1;
      return v;
    }
    return this.ident();
  }

  private compound(): Compound {
    const c: Compound = { tag: null, ids: [], classes: [], attrs: [], nots: [] };
    let any = false;
    if (this.s[this.i] === '*') { this.i++; any = true; }
    else if (/[\w-]/.test(this.s[this.i] ?? '')) { c.tag = this.ident().toLowerCase(); any = true; }
    for (;;) {
      const ch = this.s[this.i];
      if (ch === '#') { this.i++; c.ids.push(this.ident()); }
      else if (ch === '.') { this.i++; c.classes.push(this.ident()); }
      else if (ch === '[') { this.i++; c.attrs.push(this.attr()); }
      else if (this.s.startsWith(':not(', this.i)) { this.i += 5; c.nots.push(this.list(')')); this.i++; }
      else break;
      any = true;
    }
    if (!any) this.fail();
    return c;
  }

  private attr(): AttrTest {
    this.ws();
    const name = this.ident().toLowerCase();
    this.ws();
    const op = (['^=', '$=', '*=', '='] as const).find((o) => this.s.startsWith(o, this.i));
    let value = '';
    if (op !== undefined) { this.i += op.length; this.ws(); value = this.value(); this.ws(); }
    if (this.s[this.i] !== ']') this.fail();
    this.i++;
    return { name, op: op ?? '', value };
  }

  private complex(): Complex {
    const parts: { compound: Compound; combinator: ' ' | '>' | null }[] = [];
    let comb: ' ' | '>' | null = null;
    for (;;) {
      parts.push({ compound: this.compound(), combinator: comb });
      const spaced = this.ws();
      const ch = this.s[this.i];
      if (ch === '>') { this.i++; this.ws(); comb = '>'; continue; }
      if (ch === undefined || ch === ',' || ch === ')') break;
      if (!spaced) this.fail();
      comb = ' ';
    }
    // Right to left; each compound keeps the combinator joining it to its left neighbour.
    return parts.reverse();
  }

  list(end: string | null): Complex[] {
    const out: Complex[] = [];
    for (;;) {
      this.ws();
      out.push(this.complex());
      this.ws();
      if (this.s[this.i] === ',') { this.i++; continue; }
      if (end === null ? this.i === this.s.length : this.s[this.i] === end) return out;
      this.fail();
    }
  }
}

export function parseSelector(sel: string): Complex[] {
  return new Parser(sel).list(null);
}

function compoundMatches(c: Compound, v: VirtualNode): boolean {
  if (v.actualNode.nodeType !== Node.ELEMENT_NODE) return false;
  const el = v.actualNode as Element;
  if (c.tag !== null && el.localName.toLowerCase() !== c.tag) return false;
  if (c.ids.some((id) => el.id !== id)) return false;
  if (c.classes.some((k) => !el.classList.contains(k))) return false;
  for (const a of c.attrs) {
    const got = el.getAttribute(a.name);
    if (got === null) return false;
    if (a.op === '=' && got !== a.value) return false;
    if (a.op === '^=' && (a.value === '' || !got.startsWith(a.value))) return false;
    if (a.op === '$=' && (a.value === '' || !got.endsWith(a.value))) return false;
    if (a.op === '*=' && (a.value === '' || !got.includes(a.value))) return false;
  }
  return !c.nots.some((list) => list.some((cx) => complexMatches(cx, 0, v)));
}

function complexMatches(cx: Complex, k: number, v: VirtualNode): boolean {
  const part = cx[k];
  if (part === undefined) return true;
  if (!compoundMatches(part.compound, v)) return false;
  if (k + 1 >= cx.length) return true;
  if (part.combinator === '>') return v.parent !== null && complexMatches(cx, k + 1, v.parent);
  for (let p = v.parent; p !== null; p = p.parent) if (complexMatches(cx, k + 1, p)) return true;
  return false;
}

export function matchesSelector(list: readonly Complex[], v: VirtualNode): boolean {
  return list.some((cx) => complexMatches(cx, 0, v));
}

/** Virtual nodes under (and including) `root` matching `sel`, in flattened-tree order. */
export function querySelectorAll(root: VirtualNode, sel: string): VirtualNode[] {
  const list = parseSelector(sel);
  const out: VirtualNode[] = [];
  const visit = (v: VirtualNode): void => {
    if (matchesSelector(list, v)) out.push(v);
    for (const c of v.children) visit(c);
  };
  visit(root);
  return out;
}

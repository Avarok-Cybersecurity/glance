// Which elements may own an absolutely positioned `::before`/`::after` (color-contrast's
// painted pseudo-element check). A pseudo-element is positioned only by an author rule that
// names it and declares `position` (or `all`): the UA sheet positions none, and inline style
// cannot reach pseudo-elements. Each such rule's selector without its pseudo-elements, queried
// in the rule's own tree, matches a superset of the elements it can position. Anything this
// cannot read or reason about exactly gives null: every element may.

const PSEUDO = /::?(?:before|after)\b/gi;
const QUOTED = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g;
const UNSCOPED = /:host\b|::slotted\b|::part\b|:scope\b|&/i;
const ALL = /(?:^|[;{\s])all\s*:/i;

class Unknown extends Error {}

/** The selector list without its pseudo-elements, or Unknown when that is not a superset. */
function stripped(selector: string): string {
  const all = selector.match(PSEUDO)?.length ?? 0;
  const outside = selector.replace(QUOTED, '').match(PSEUDO)?.length ?? 0;
  if (all !== outside || UNSCOPED.test(selector)) throw new Unknown();
  // A pseudo-element that is its compound's only part (`.a > ::before`) stands for `*`.
  return selector.replace(PSEUDO, (_, at: number, text: string) => (/(?:^|[\s,>+~(])$/.test(text.slice(0, at)) ? '*' : ''));
}

/** A selector list split at its top-level commas. */
function parts(list: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let start = 0;
  let quote = '';
  for (let i = 0; i < list.length; i++) {
    const ch = list[i];
    if (quote !== '') {
      if (ch === '\\') i++;
      else if (ch === quote) quote = '';
    } else if (ch === '"' || ch === "'") quote = ch;
    else if (ch === '(' || ch === '[') depth++;
    else if (ch === ')' || ch === ']') depth--;
    else if (ch === ',' && depth === 0) {
      out.push(list.slice(start, i));
      start = i + 1;
    }
  }
  out.push(list.slice(start));
  return out;
}

/** A nested rule's selector made absolute (CSS Nesting): `&` is the parent; without one the
 * selector is relative to the parent as a descendant. */
function absolute(selector: string, parent: string | null): string {
  if (parent === null) return selector;
  if (selector.replace(QUOTED, '').split('&').length !== selector.split('&').length) throw new Unknown();
  const is = `:is(${parent})`;
  return parts(selector).map((p) => (p.includes('&') ? p.replaceAll('&', is) : `${is} ${p.trim()}`)).join(', ');
}

/** The rule may set `position` on what it selects (nested rules may hold declarations). */
function positions(rule: CSSStyleRule): boolean {
  return rule.style.getPropertyValue('position') !== '' || ALL.test(rule.style.cssText) || rule.cssRules.length > 0;
}

/** The selectors of `sheet`'s rules that may position a pseudo-element. */
function selectors(sheet: CSSStyleSheet, out: string[]): void {
  let rules: CSSRuleList;
  try {
    rules = sheet.cssRules;
  } catch {
    throw new Unknown();
  }
  // `parent` is the enclosing style rule's absolute selector, for nested rules.
  const visit = (list: CSSRuleList, parent: string | null): void => {
    for (const rule of Array.from(list)) {
      if (rule instanceof CSSStyleRule) {
        const selector = absolute(rule.selectorText, parent);
        const names = selector.match(PSEUDO) !== null;
        if (names && positions(rule)) out.push(stripped(selector));
        // Under a pseudo-element rule (already counted) nested rules reach only that element.
        if (rule.cssRules.length > 0 && !names) visit(rule.cssRules, selector);
      } else if (rule instanceof CSSImportRule) {
        if (rule.styleSheet === null) throw new Unknown();
        selectors(rule.styleSheet, out);
      } else if ('cssRules' in rule) {
        visit((rule as CSSGroupingRule).cssRules, parent);
      }
    }
  };
  visit(rules, null);
}

function sheetsOf(root: Document | ShadowRoot): CSSStyleSheet[] {
  for (const link of Array.from(root.querySelectorAll('link[rel~="stylesheet" i]'))) {
    if ((link as HTMLLinkElement).sheet === null) throw new Unknown();
  }
  return [...Array.from(root.styleSheets), ...root.adoptedStyleSheets];
}

/**
 * One byte per row: 1 where the element may own a positioned pseudo-element (and for every
 * row not in a tree this read), 0 where it cannot. Null when the sheets cannot be reasoned
 * about.
 */
export function pseudoOwners(
  doc: Document,
  nodes: readonly Node[],
  rows: WeakMap<Node, number>,
): Uint8Array | null {
  const out = new Uint8Array(nodes.length).fill(1);
  const roots: (Document | ShadowRoot)[] = [doc];
  for (const n of nodes) {
    const sr = n.nodeType === Node.ELEMENT_NODE ? (n as Element).shadowRoot : null;
    if (sr !== null) roots.push(sr);
  }
  try {
    for (const root of roots) {
      const found: string[] = [];
      for (const s of sheetsOf(root)) selectors(s, found);
      const mark = (list: NodeListOf<Element>, v: number): void => {
        for (const el of Array.from(list)) {
          const row = rows.get(el);
          if (row !== undefined) out[row] = v;
        }
      };
      mark(root.querySelectorAll('*'), 0);
      if (found.length > 0) mark(root.querySelectorAll(found.join(',')), 1);
    }
  } catch (e) {
    if (e instanceof Unknown || e instanceof DOMException) return null;
    throw e;
  }
  return out;
}

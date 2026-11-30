// The one walk of the flattened tree (docs/spec/concepts-tree.md): open shadow roots replace a
// host's children, slots are replaced by what they render, templates and comments are skipped.
// Fills the snapshot tables (schema/snapshot.json) and keeps row -> DOM node for the host.
import {
  KIND_ELEMENT, KIND_TEXT, NONE, NS_HTML, NS_MATHML, NS_OTHER, NS_SVG,
  createTables, readDocument, readElementProps, readTextProps,
  type Tables,
} from '../generated/snapshot.js';
import type { ReadInternals } from './internals.js';
import { SiblingIndex } from './siblings.js';
import { Interner } from './strings.js';

/** Which nodes start or stop the context (options-context.md), already resolved to nodes. */
export interface ContextSets {
  include: ReadonlySet<Node>;
  exclude: ReadonlySet<Node>;
}

export interface Collected {
  tables: Tables;
  strings: string[];
  /** Row -> DOM node. */
  nodes: Node[];
  /** DOM element -> row. */
  rows: WeakMap<Node, number>;
}

const NAMESPACES: Record<string, number> = {
  'http://www.w3.org/1999/xhtml': NS_HTML,
  'http://www.w3.org/2000/svg': NS_SVG,
  'http://www.w3.org/1998/Math/MathML': NS_MATHML,
};

function isShadowSlot(n: Node): n is HTMLSlotElement {
  return n.nodeType === Node.ELEMENT_NODE && (n as Element).localName === 'slot'
    && (n as Element).namespaceURI === 'http://www.w3.org/1999/xhtml' && n.getRootNode() instanceof ShadowRoot;
}

/** Flattened children: shadow root content for open hosts, else DOM children; slots expand.
 * `slotted[i]` marks a child a slot assigned, which belongs to another tree than its parent. */
function flatChildren(n: Node, out: Node[], slotted: boolean[]): void {
  const host = n.nodeType === Node.ELEMENT_NODE ? (n as Element).shadowRoot : null;
  const parent: Node = host ?? n;
  for (let c = parent.firstChild; c !== null; c = c.nextSibling) {
    if (isShadowSlot(c)) {
      for (const a of c.assignedNodes({ flatten: true })) { out.push(a); slotted.push(true); }
    } else {
      out.push(c);
      slotted.push(false);
    }
  }
}

/** `internals` reads what each element's ElementInternals expose (collector/internals.ts). */
export function collect(doc: Document, ctx: ContextSets, internals: ReadInternals): Collected {
  const t = createTables();
  const s = new Interner();
  const nodes: Node[] = [];
  const rows = new WeakMap<Node, number>();
  const roots = new Map<Node, number>([[doc, 0]]);
  const siblings = new SiblingIndex();
  t.roots.host.push(NONE);
  readDocument(doc, t.document, s.intern);
  const root = doc.documentElement;
  if (root === null) throw new Error('glance: the document has no root element');

  /** `root` is the row's root id when the caller knows it (its parent's, or the host's shadow
   * root), else null: asking every node for getRootNode() walks to its root each time. */
  const rootOf = (n: Node): number => {
    const id = roots.get(n.getRootNode());
    if (id === undefined) throw new Error('glance collector: node in an unknown root');
    return id;
  };
  const visit = (n: Node, parent: number, inContext: boolean, known: number | null): void => {
    const kind = n.nodeType;
    if (kind !== Node.ELEMENT_NODE && kind !== Node.TEXT_NODE) return;
    let state = inContext;
    if (ctx.include.has(n)) state = true;
    if (ctx.exclude.has(n)) state = false;
    const row = nodes.length;
    nodes.push(n);
    rows.set(n, row);
    const nd = t.nodes;
    nd.parent.push(parent === -1 ? NONE : parent);
    nd.ctx.push(state ? 1 : 0);
    const rootId = known ?? rootOf(n);
    nd.root.push(rootId);
    nd.attrStart.push(t.attrs.name.length);
    if (kind === Node.TEXT_NODE) {
      nd.kind.push(KIND_TEXT);
      nd.tag.push(NONE);
      nd.ns.push(0);
      nd.data.push(s.intern((n as Text).data));
      nd.attrCount.push(0);
      nd.domParent.push(NONE);
      for (const c of [nd.nthChild, nd.nthOfType, nd.siblings, nd.sameType]) c.push(0);
      readTextProps(nd);
      return;
    }
    const el = n as Element;
    nd.kind.push(KIND_ELEMENT);
    nd.tag.push(s.intern(el.localName));
    nd.ns.push(NAMESPACES[el.namespaceURI ?? ''] ?? NS_OTHER);
    nd.data.push(NONE);
    const attrs = el.attributes;
    for (let i = 0; i < attrs.length; i++) {
      const a = attrs[i] as Attr;
      t.attrs.name.push(s.intern(a.name));
      t.attrs.value.push(s.intern(a.value));
    }
    nd.attrCount.push(attrs.length);
    for (const [name, value] of internals(el)) {
      t.internals.node.push(row);
      t.internals.name.push(s.intern(name));
      t.internals.value.push(s.intern(value));
    }
    const domParent = el.parentElement === null ? undefined : rows.get(el.parentElement);
    nd.domParent.push(domParent ?? NONE);
    const pos = siblings.of(el);
    nd.nthChild.push(pos.nthChild);
    nd.nthOfType.push(pos.nthOfType);
    nd.siblings.push(pos.siblings);
    nd.sameType.push(pos.sameType);
    readElementProps(el, nd, s.intern);
    let childRoot = rootId;
    if (el.shadowRoot !== null) {
      childRoot = t.roots.host.length;
      roots.set(el.shadowRoot, childRoot);
      t.roots.host.push(row);
    }
    const kids: Node[] = [];
    const slotted: boolean[] = [];
    flatChildren(el, kids, slotted);
    kids.forEach((k, i) => visit(k, row, state, slotted[i] === true ? null : childRoot));
  };
  visit(root, -1, ctx.include.has(doc), 0);
  return { tables: t, strings: s.strings, nodes, rows };
}

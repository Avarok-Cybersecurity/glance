// Virtual nodes of the flattened tree (concepts-tree.md, api-utils.md setup): built from the
// collector's own walk, so the tree rule authors see is exactly the one the core tests.
import type { Collected } from '../collector/walk.js';
import { NONE } from '../generated/snapshot.js';

export interface VirtualProps {
  nodeName: string;
  nodeType: number;
  id: string | null;
  nodeValue: string | null;
}

export class VirtualNode {
  readonly children: VirtualNode[] = [];

  constructor(
    readonly actualNode: Node,
    public parent: VirtualNode | null,
    readonly shadowId: string | undefined,
    /** The node's row in the snapshot the tree was built from. */
    readonly row: number,
  ) {}

  get props(): VirtualProps {
    const n = this.actualNode;
    const el = n.nodeType === Node.ELEMENT_NODE ? (n as Element) : null;
    return {
      nodeName: el === null ? n.nodeName.toLowerCase() : el.localName,
      nodeType: n.nodeType,
      id: el === null ? null : el.id,
      nodeValue: n.nodeValue,
    };
  }

  attr(name: string): string | null {
    return this.actualNode.nodeType === Node.ELEMENT_NODE ? (this.actualNode as Element).getAttribute(name) : null;
  }

  hasAttr(name: string): boolean {
    return this.actualNode.nodeType === Node.ELEMENT_NODE && (this.actualNode as Element).hasAttribute(name);
  }

  get boundingClientRect(): DOMRect {
    if (this.actualNode.nodeType !== Node.ELEMENT_NODE) throw new TypeError('glance: a text node has no bounding box');
    return (this.actualNode as Element).getBoundingClientRect();
  }
}

export interface Tree {
  root: VirtualNode;
  byNode: WeakMap<Node, VirtualNode>;
  byRow: Map<number, VirtualNode>;
}

/** The virtual tree of `collected` rooted at `rootNode` (the document element by default). */
export function buildTree(collected: Collected, rootNode: Node): Tree {
  const rootRow = collected.rows.get(rootNode);
  if (rootRow === undefined) throw new TypeError('glance: the node is not in the flattened tree');
  const { parent, root } = collected.tables.nodes;
  const byNode = new WeakMap<Node, VirtualNode>();
  const byRow = new Map<number, VirtualNode>();
  const shadowId = (row: number): string | undefined => {
    const r = root[row] ?? 0;
    return r === 0 ? undefined : `glance-shadow-${r}`;
  };
  for (let row = rootRow; row < collected.nodes.length; row++) {
    const p = parent[row] ?? NONE;
    const pv = row === rootRow ? null : byRow.get(p);
    if (row !== rootRow && pv === undefined) break;
    const node = collected.nodes[row] as Node;
    const v = new VirtualNode(node, pv ?? null, shadowId(row), row);
    pv?.children.push(v);
    byNode.set(node, v);
    byRow.set(row, v);
  }
  const top = byRow.get(rootRow) as VirtualNode;
  return { root: top, byNode, byRow };
}

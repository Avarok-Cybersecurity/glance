// axe.setup / axe.teardown and the cached tree the utils and commons read (api-utils.md):
// one flattened-tree walk of the document, its packed snapshot, and the virtual nodes.
import { pack } from '../collector/pack.js';
import { internalsReader, type ElementInternalsEntry } from '../collector/internals.js';
import { collect, type Collected } from '../collector/walk.js';
import { PageHost } from '../host/host.js';
import { buildTree, type Tree, type VirtualNode } from './vnode.js';

export const ALREADY_SETUP = 'Axe is already setup. Call `axe.teardown()` before calling `axe.setup` again.';

export interface Cached {
  tree: Tree;
  collected: Collected;
  packed: Uint8Array;
  host: PageHost;
}

export class TreeState {
  current: Cached | null = null;

  constructor(
    private readonly win: () => Window,
    private readonly internals: () => readonly ElementInternalsEntry[] | null,
  ) {}

  private build(node: Node | undefined): Cached {
    const doc = node?.ownerDocument ?? this.win().document;
    const root = node ?? doc.documentElement;
    if (root === null) throw new TypeError('glance: the document has no root element');
    const collected = collect(doc, { include: new Set([doc]), exclude: new Set() }, internalsReader(doc, this.internals()));
    const tree = buildTree(collected, root);
    return { tree, collected, packed: pack(collected.tables, collected.strings), host: new PageHost(this.win(), collected.nodes, collected.rows) };
  }

  setup(node?: Node): VirtualNode {
    if (this.current !== null) throw new Error(ALREADY_SETUP);
    this.current = this.build(node);
    return this.current.tree.root;
  }

  teardown(): void {
    this.current = null;
  }

  /** getFlattenedTree: builds the tree for `node` and makes it the cached one. */
  flattened(node?: Node): VirtualNode[] {
    this.current = this.build(node);
    return [this.current.tree.root];
  }

  nodeFromTree(a: unknown, b?: unknown): VirtualNode | null {
    const node = (b ?? a) as Node;
    return this.current?.tree.byNode.get(node) ?? null;
  }

  /** The cached tree, for members that cannot work without one. */
  require(message: string, kind: 'Error' | 'TypeError'): Cached {
    if (this.current !== null) return this.current;
    throw kind === 'TypeError' ? new TypeError(message) : new Error(message);
  }
}

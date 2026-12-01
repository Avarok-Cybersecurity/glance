// axe.utils.DqElement and nodeSerializer (api-utils.md): an element serialised as in results,
// with selectors from the core over the tree axe.setup built.
import type { Engine, CoreRelated } from '../api/core-types.js';
import type { NodeSpec } from '../api/reporter-types.js';
import { mergeSpec } from '../frames/finish.js';
import { specOf } from '../frames/from-core.js';
import type { TreeState } from './tree-state.js';

const NO_TREE = 'Expect axe._selectorData to be set up';

export function makeDqElement(tree: TreeState, engine: () => Engine, noHtml: () => boolean) {
  const toSpec = (node: unknown, absolutePaths: boolean): NodeSpec => {
    const c = tree.require(NO_TREE, 'Error');
    const actual = typeof node === 'object' && node !== null && 'actualNode' in node ? (node as { actualNode: Node }).actualNode : node as Node;
    const row = c.collected.rows.get(actual);
    if (row === undefined) throw new Error('glance: the element is not in the tree axe.setup built');
    const flags = { selectors: true, ancestry: true, xpath: true, absolutePaths };
    const [r] = JSON.parse(engine().paths(c.packed, JSON.stringify(flags), Uint32Array.of(row))) as CoreRelated[];
    return specOf({ nodes: c.collected.nodes, noHtml: noHtml(), elementRef: false, sources: new Map() }, r as CoreRelated);
  };

  class DqElement {
    readonly element: Element;
    private readonly absolutePaths: boolean;
    private memo: NodeSpec | null = null;

    constructor(element: Element, options?: { absolutePaths?: boolean }) {
      this.element = element;
      this.absolutePaths = options?.absolutePaths === true;
    }

    /** Selectors are computed on first use, from the tree axe.setup built. */
    private get spec(): NodeSpec {
      this.memo ??= toSpec(this.element, this.absolutePaths);
      return this.memo;
    }

    get selector(): NodeSpec['selector'] { return this.spec.selector; }
    get ancestry(): NodeSpec['ancestry'] { return this.spec.ancestry; }
    get xpath(): NodeSpec['xpath'] { return this.spec.xpath; }
    get source(): NodeSpec['source'] { return this.spec.source; }
    get nodeIndexes(): number[] { return this.spec.nodeIndexes; }
    get fromFrame(): boolean { return this.spec.fromFrame; }

    toJSON(): NodeSpec {
      const { element: _e, ...rest } = this.spec;
      return rest;
    }

    static mergeSpecs(child: NodeSpec, parentFrame: NodeSpec): NodeSpec {
      return mergeSpec([parentFrame], child);
    }
  }

  const nodeSerializer = {
    toSpec: (node: unknown): NodeSpec => toSpec(node, false),
    dqElmToSpec: (dq: DqElement, options?: { elementRef?: boolean }): NodeSpec =>
      options?.elementRef === true ? { ...dq.toJSON(), element: dq.element } : dq.toJSON(),
    mergeSpecs: (nodeSpec: NodeSpec, parentSpec: NodeSpec): NodeSpec => mergeSpec([parentSpec], nodeSpec),
    update(custom: { toSpec?: unknown; mergeSpecs?: unknown }): void {
      if (custom.toSpec !== undefined || custom.mergeSpecs !== undefined) {
        throw new Error('glance does not support custom node serializers yet');
      }
    },
  };
  return { DqElement, nodeSerializer };
}

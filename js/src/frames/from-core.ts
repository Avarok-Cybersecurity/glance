// The core's output for one window -> partial rules: rows become serialised elements (with
// their source, read from the live DOM here, the only place it exists).
import type { CoreCheck, CoreNode, CoreOutput, CoreRelated } from '../api/core-types.js';
import type { NodeSpec } from '../api/reporter-types.js';
import { getElementSource } from '../api/source.js';
import type { PartialCheck, PartialNode, PartialRule } from './types.js';

export interface SpecContext {
  nodes: readonly Node[];
  noHtml: boolean;
  /** Keep live element references (top-window `run` with `elementRef`; never in JSON). */
  elementRef: boolean;
}

export function specOf(c: SpecContext, n: CoreRelated): NodeSpec {
  const node = c.nodes[n.node];
  if (node === undefined) throw new Error(`glance: core returned unknown row ${n.node}`);
  const out: NodeSpec = {
    selector: n.target ?? [],
    source: c.noHtml ? null : getElementSource(node),
    xpath: n.xpath ?? [],
    ancestry: n.ancestry ?? [],
    nodeIndexes: [n.node],
    fromFrame: false,
  };
  if (c.elementRef) out.element = node as Element;
  return out;
}

function check(c: SpecContext, k: CoreCheck): PartialCheck {
  return { id: k.id, data: k.data, impact: k.impact, relatedNodes: k.related.map((r) => specOf(c, r)) };
}

function node(c: SpecContext, n: CoreNode): PartialNode {
  return {
    node: specOf(c, n),
    outcome: n.result,
    impact: n.impact,
    any: n.any.map((k) => check(c, k)),
    all: n.all.map((k) => check(c, k)),
    none: n.none.map((k) => check(c, k)),
  };
}

export function fromCore(c: SpecContext, out: CoreOutput, reviewOnFail: ReadonlyMap<string, boolean>): PartialRule[] {
  return out.rules.map((r) => {
    const nodes = [...r.passes, ...r.incomplete, ...r.violations]
      .sort((a, b) => a.node - b.node)
      .map((n) => node(c, n));
    const rule: PartialRule = { id: r.id, pageLevel: r.pageLevel, reviewOnFail: reviewOnFail.get(r.id) === true, nodes };
    if (r.error !== undefined) {
      const message = `${r.error.message} Skipping ${r.id} rule.`;
      rule.error = {
        name: r.error.name,
        message,
        method: r.error.method,
        stack: `${r.error.name}: ${message}\n    at glance core (${r.error.method})`,
      };
    }
    return rule;
  });
}

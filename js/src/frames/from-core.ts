// The core's raw output for one window -> partial rules: rows become serialised elements (with
// their source, read from the live DOM here, the only place it exists).
import type { CoreEvaluated, CoreRelated, CoreRule } from '../api/core-types.js';
import type { NodeSpec } from '../api/reporter-types.js';
import { getElementSource } from '../api/source.js';
import { restoreUndefined } from '../api/undefined.js';
import { partialRule, type PartialCheck, type PartialNode, type PartialRule } from './types.js';

export const ERROR_OCCURRED = 'error-occurred';

export interface SpecContext {
  nodes: readonly Node[];
  noHtml: boolean;
  /** Keep live element references (top-window `run` with `elementRef`; never in JSON). */
  elementRef: boolean;
  /** Each node's source, read once per run: a node is listed by many rules. */
  sources: Map<Node, string>;
}

function sourceOf(c: SpecContext, node: Node): string {
  let s = c.sources.get(node);
  if (s === undefined) {
    s = getElementSource(node);
    c.sources.set(node, s);
  }
  return s;
}

export function specOf(c: SpecContext, n: CoreRelated): NodeSpec {
  const node = c.nodes[n.node];
  if (node === undefined) throw new Error(`glance: core returned unknown row ${n.node}`);
  const out: NodeSpec = {
    selector: n.target ?? [],
    source: c.noHtml ? null : sourceOf(c, node),
    xpath: n.xpath ?? [],
    ancestry: n.ancestry ?? [],
    nodeIndexes: [n.node],
    fromFrame: false,
  };
  if (c.elementRef) out.element = node as Element;
  return out;
}

export function partialCheck(id: string, data: unknown, result: boolean | null, relatedNodes: NodeSpec[]): PartialCheck {
  const out: PartialCheck = { id, data, relatedNodes };
  if (result !== null) out.result = result;
  return out;
}

function node(c: SpecContext, n: CoreEvaluated): PartialNode {
  const out: PartialNode = { any: [], all: [], none: [], node: specOf(c, n) };
  for (const k of n.checks) {
    out[k.group].push(partialCheck(k.id, restoreUndefined(k.data), k.result, k.related.map((r) => specOf(c, r))));
  }
  return out;
}

/** The node a rule threw on, listing only `error-occurred` (it cannot tell). */
export function errorNode(spec: NodeSpec): PartialNode {
  return { any: [], all: [], none: [partialCheck(ERROR_OCCURRED, null, null, [])], node: spec };
}

export function fromCore(c: SpecContext, r: CoreRule): PartialRule {
  if (r.error === undefined) return partialRule(r.id, r.pageLevel, (r.evaluated ?? []).map((n) => node(c, n)));
  const at = [...r.passes, ...r.incomplete, ...r.violations][0];
  if (at === undefined) throw new Error(`glance: rule ${r.id} failed on no node`);
  const message = `${r.error.message} Skipping ${r.id} rule.`;
  const rule = partialRule(r.id, r.pageLevel, [errorNode(specOf(c, at))]);
  rule.error = {
    name: r.error.name,
    message,
    method: r.error.method,
    stack: `${r.error.name}: ${message}\n    at glance core (${r.error.method})`,
  };
  return rule;
}

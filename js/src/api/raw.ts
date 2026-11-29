// Core output -> the raw reporter format (api-reporters.md): serialised nodes with their
// source, messages rendered from rules.json.
import type { EffectiveRule } from './config.js';
import type { CoreCheck, CoreNode, CoreOutput, CoreRelated } from './core-types.js';
import { checkMessage } from './messages.js';
import type { NodeSpec, RawCheck, RawNode, RawRule } from './reporter-types.js';
import { getElementSource } from './source.js';

export interface RawContext {
  nodes: readonly Node[];
  rules: ReadonlyMap<string, EffectiveRule>;
  helpUrl: (r: EffectiveRule) => string;
  noHtml: boolean;
  elementRef: boolean;
}

function spec(c: RawContext, n: CoreRelated): NodeSpec {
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

function check(c: RawContext, k: CoreCheck, outcome: CoreNode['result']): RawCheck {
  return {
    id: k.id,
    data: k.data,
    impact: k.impact,
    message: checkMessage(k.id, outcome, k.data),
    relatedNodes: k.related.map((r) => spec(c, r)),
  };
}

function node(c: RawContext, n: CoreNode): RawNode {
  return {
    any: n.any.map((k) => check(c, k, n.result)),
    all: n.all.map((k) => check(c, k, n.result)),
    none: n.none.map((k) => check(c, k, n.result)),
    impact: n.impact,
    result: n.result,
    node: spec(c, n),
  };
}

export function toRaw(c: RawContext, out: CoreOutput): RawRule[] {
  return out.rules.map((r) => {
    const rule = c.rules.get(r.id);
    if (rule === undefined) throw new Error(`glance: core returned unknown rule ${r.id}`);
    const raw: RawRule = {
      id: r.id,
      result: r.result,
      pageLevel: r.pageLevel,
      impact: r.impact,
      tags: rule.tags,
      description: rule.description,
      help: rule.help,
      helpUrl: c.helpUrl(rule),
      inapplicable: [],
      passes: r.passes.map((n) => node(c, n)),
      incomplete: r.incomplete.map((n) => node(c, n)),
      violations: r.violations.map((n) => node(c, n)),
    };
    if (r.error !== undefined) {
      const message = `${r.error.message} Skipping ${r.id} rule.`;
      raw.error = {
        message,
        stack: `${r.error.name}: ${message}\n    at glance core (${r.error.method})`,
        name: r.error.name,
        ruleId: r.id,
        method: r.error.method,
      };
    }
    return raw;
  });
}

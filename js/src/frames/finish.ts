// Combines partial results (api-frames.md, finishRun): walks them in depth-first pre-order,
// prefixes frame content with its frame's selectors, places it at the frame's position,
// settles frame-tested, runs check `after` steps, and classifies everything with the core's
// aggregation. Touches no DOM, so it runs in any window that has the engine.
import type { Config, EffectiveRule } from '../api/config.js';
import type { Engine } from '../api/core-types.js';
import type { NodeSpec, RawRule } from '../api/reporter-types.js';
import { FRAME_TESTED, settleFrameTested } from './frame-tested.js';
import { applyAfter } from './after.js';
import { preloadLast } from '../api/preload.js';
import { toRawRule, type AggregatedRule } from './raw-rule.js';
import type { PartialNode, PartialResult, PartialRule } from './types.js';

export interface FinishDeps {
  config: Config;
  engine: Engine;
}

interface Placed {
  partial: PartialResult;
  prefix: NodeSpec[];
  /** Per entry of `partial.frames`: whether that frame's results arrived. */
  tested: boolean[];
}

function isPartial(x: unknown): x is PartialResult {
  return typeof x === 'object' && x !== null && Array.isArray((x as PartialResult).results)
    && Array.isArray((x as PartialResult).frames);
}

/** Depth-first pre-order: a frame's subtree follows it; `null` marks a frame not tested. */
function place(list: readonly unknown[]): Placed[] {
  const out: Placed[] = [];
  let i = 0;
  const visit = (prefix: NodeSpec[]): void => {
    const partial = list[i++];
    if (!isPartial(partial)) throw new TypeError('glance: a partial result is not one runPartial returned');
    const entry: Placed = { partial, prefix, tested: [] };
    out.push(entry);
    for (const frame of partial.frames) {
      const next = list[i];
      if (next === null) i++;
      const ok = next !== null && next !== undefined;
      entry.tested.push(ok);
      if (ok) visit([...prefix, frame]);
    }
  };
  visit([]);
  if (i < list.length) throw new TypeError('glance: more partial results than frames to place them in');
  return out;
}

export function mergeSpec(prefix: readonly NodeSpec[], s: NodeSpec): NodeSpec {
  if (prefix.length === 0) return s;
  return {
    selector: [...prefix.flatMap((p) => p.selector), ...s.selector],
    source: s.source,
    xpath: [...prefix.flatMap((p) => p.xpath), ...s.xpath],
    ancestry: [...prefix.flatMap((p) => p.ancestry), ...s.ancestry],
    nodeIndexes: [...prefix.flatMap((p) => p.nodeIndexes), ...s.nodeIndexes],
    fromFrame: true,
  };
}

function placedNode(p: Placed, n: PartialNode): PartialNode {
  const frameTested = n.all.some((c) => c.id === FRAME_TESTED);
  // The top window's own nodes need no prefix (mergeSpec is the identity), so stay as they are.
  if (p.prefix.length === 0 && !frameTested) return n;
  const fix = (cs: PartialNode['any']): PartialNode['any'] =>
    cs.map((c) => ({ ...c, relatedNodes: c.relatedNodes.map((r) => mergeSpec(p.prefix, r)) }));
  const own = frameTested ? settleFrameTested(n, p.partial.frames, p.tested) : n;
  return { any: fix(own.any), all: fix(own.all), none: fix(own.none), node: mergeSpec(p.prefix, own.node) };
}

function byPosition(a: PartialNode, b: PartialNode): number {
  const x = a.node.nodeIndexes;
  const y = b.node.nodeIndexes;
  for (let i = 0; i < Math.min(x.length, y.length); i++) {
    const d = (x[i] as number) - (y[i] as number);
    if (d !== 0) return d;
  }
  return x.length - y.length;
}

/** A page-level rule judges the page once: the nodes every document reported are one node, the
 * first in document order, holding all their checks in order (observed in the differential's
 * default mode: bypass over several frames). */
export function onePageNode(nodes: PartialNode[]): PartialNode[] {
  const [first, ...rest] = nodes;
  if (first === undefined || rest.length === 0) return nodes;
  const all = (k: 'any' | 'all' | 'none'): PartialNode['any'] => nodes.flatMap((n) => n[k]);
  return [{ node: first.node, any: all('any'), all: all('all'), none: all('none') }];
}

export function finishRaw(deps: FinishDeps, partials: unknown, resultTypes: string[] | null): { raw: RawRule[]; top: PartialResult | null } {
  if (!Array.isArray(partials)) throw new TypeError('glance: finishRun expects an array of partial results');
  if (partials.length === 0) return { raw: [], top: null };
  const placed = place(partials);
  const registry = preloadLast(deps.config.effectiveRules());
  const merged = new Map<string, { nodes: PartialNode[]; first: PartialRule }>();
  for (const p of placed) {
    for (const r of p.partial.results) {
      const m = merged.get(r.id) ?? { nodes: [], first: r };
      if (m.first.error === undefined && r.error !== undefined) m.first = r;
      for (const n of r.nodes) m.nodes.push(placedNode(p, n));
      merged.set(r.id, m);
    }
  }
  for (const id of merged.keys()) {
    if (!registry.some((r) => r.id === id)) {
      throw new Error(`glance: finishRun got results of rule ${id}, which this window does not know; configure it here too`);
    }
  }
  const rules: { rule: EffectiveRule; first: PartialRule; nodes: PartialNode[] }[] = [];
  for (const rule of registry) {
    const m = merged.get(rule.id);
    if (m === undefined) continue;
    const sorted = m.nodes.sort(byPosition);
    rules.push({ rule, first: m.first, nodes: applyAfter(deps.config, m.first.pageLevel ? onePageNode(sorted) : sorted) });
  }
  const request = {
    resultTypes,
    rules: rules.map(({ rule, nodes }) => ({
      reviewOnFail: rule.reviewOnFail,
      nodes: nodes.map((n) => ({
        checks: [...n.any.map((c) => ['any', c] as const), ...n.all.map((c) => ['all', c] as const), ...n.none.map((c) => ['none', c] as const)]
          .map(([group, c]) => ({ group, result: c.result ?? null, impact: deps.config.checkImpact(rule, c.id) })),
      })),
    })),
  };
  const out = JSON.parse(deps.engine.aggregate(JSON.stringify(request))) as { rules: AggregatedRule[] };
  const raw = rules.map((r, i) => toRawRule(deps.config, r.rule, r.first, r.nodes, out.rules[i] as AggregatedRule));
  return { raw, top: placed[0]?.partial ?? null };
}

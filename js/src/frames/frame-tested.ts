// frame-tested (results-shape.md): one node per in-context frame. Its check passes when the
// frame's results arrived and cannot tell otherwise. Which applies is known only when the
// partial results are finished (settleFrameTested), so the partial check has no result.
import type { EffectiveRule } from '../api/config.js';
import type { NodeSpec } from '../api/reporter-types.js';
import { partialCheck } from './from-core.js';
import { partialRule, type PartialNode, type PartialRule } from './types.js';

export const FRAME_TESTED = 'frame-tested';

export function frameTestedRule(rule: EffectiveRule, frames: readonly { spec: NodeSpec }[]): PartialRule {
  if (rule.id !== FRAME_TESTED) throw new Error(`glance: no API-layer implementation of rule ${rule.id}`);
  return partialRule(rule.id, rule.pageLevel, frames.map((f) => ({
    any: [],
    all: rule.checks.map((c) => partialCheck(c.id, null, null, [])),
    none: [],
    node: f.spec,
  })));
}

const key = (s: NodeSpec): string => JSON.stringify(s.selector);

/** At finish: the check passes on a frame of `frames` whose results arrived (`tested`). */
export function settleFrameTested(n: PartialNode, frames: readonly NodeSpec[], tested: readonly boolean[]): PartialNode {
  const i = frames.findIndex((f) => key(f) === key(n.node));
  if (i < 0 || tested[i] !== true) return n;
  return { ...n, all: n.all.map((c) => (c.id === FRAME_TESTED ? { ...c, result: true } : c)) };
}

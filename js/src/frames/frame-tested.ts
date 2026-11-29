// frame-tested (results-shape.md): one node per in-context frame. Its check passes when the
// frame's results arrived and cannot tell otherwise; which applies is known only when the
// partial results are finished, so the node keeps the frame's index until then.
import type { EffectiveRule } from '../api/config.js';
import type { NodeSpec } from '../api/reporter-types.js';
import type { PartialRule } from './types.js';

export const FRAME_TESTED = 'frame-tested';

export function frameTestedRule(rule: EffectiveRule, frames: readonly { spec: NodeSpec }[], contacted: boolean): PartialRule {
  if (rule.id !== FRAME_TESTED) throw new Error(`glance: no API-layer implementation of rule ${rule.id}`);
  return {
    id: rule.id,
    pageLevel: rule.pageLevel,
    reviewOnFail: rule.reviewOnFail,
    nodes: frames.map((f, i) => {
      const node: PartialRule['nodes'][number] = {
        node: f.spec,
        any: [],
        all: rule.checks.map((c) => ({ id: c.id, data: null, impact: rule.impact, relatedNodes: [], result: null })),
        none: [],
      };
      if (contacted) node.frame = i;
      return node;
    }),
  };
}

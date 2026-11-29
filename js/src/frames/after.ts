// Check `after` steps (api-configure.md): each receives the check's results on every node of
// the rule, from all frames, and returns the ones to keep. Nodes left with no checks are dropped.
import type { Config } from '../api/config.js';
import type { AfterResult } from '../api/custom-types.js';
import type { PartialCheck, PartialNode } from './types.js';

export function applyAfter(config: Config, nodes: PartialNode[]): PartialNode[] {
  const ids = new Set(nodes.flatMap((n) => [...n.any, ...n.all, ...n.none].map((c) => c.id)));
  let current = nodes;
  for (const id of ids) {
    const conf = config.checks.get(id);
    const after = conf?.after;
    if (after === undefined) continue;
    const pairs: { result: AfterResult; check: PartialCheck }[] = [];
    for (const n of current) {
      for (const c of [...n.any, ...n.all, ...n.none]) {
        if (c.id !== id || n.outcome !== undefined) continue;
        pairs.push({ check: c, result: { id, data: c.data, result: c.result === null ? undefined : c.result, relatedNodes: c.relatedNodes, node: n.node } });
      }
    }
    const kept = after(pairs.map((p) => p.result), conf?.options ?? null);
    if (!Array.isArray(kept)) throw new TypeError(`glance: the after step of check ${id} must return an array`);
    const keep = new Set(pairs.filter((p) => kept.includes(p.result)).map((p) => p.check));
    const drop = new Set(pairs.map((p) => p.check).filter((c) => !keep.has(c)));
    current = current.flatMap((n) => {
      const cut = (cs: PartialCheck[]): PartialCheck[] => cs.filter((c) => !drop.has(c));
      const next = { ...n, any: cut(n.any), all: cut(n.all), none: cut(n.none) };
      const emptied = next.any.length + next.all.length + next.none.length === 0
        && n.any.length + n.all.length + n.none.length > 0;
      return emptied ? [] : [next];
    });
  }
  return current;
}

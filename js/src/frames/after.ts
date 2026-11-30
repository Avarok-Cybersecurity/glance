// Check `after` steps (api-configure.md): each receives the check's results on every node of
// the rule, from all frames, and returns the ones to keep, with any result or data it changed.
// Nodes left with no checks are dropped. A configured `after` replaces a built-in one.
import type { Config } from '../api/config.js';
import type { AfterResult } from '../api/custom-types.js';
import { BUILTIN_AFTER } from './builtin-after.js';
import type { PartialCheck, PartialNode } from './types.js';

/** The check as the after step left it: its result (absent = cannot tell) and data. */
function settle(c: PartialCheck, r: AfterResult): PartialCheck {
  const out: PartialCheck = { id: c.id, data: r.data, relatedNodes: c.relatedNodes };
  if (r.result !== undefined) out.result = r.result;
  return out;
}

export function applyAfter(config: Config, nodes: PartialNode[]): PartialNode[] {
  const ids = new Set<string>();
  for (const n of nodes) for (const cs of [n.any, n.all, n.none]) for (const c of cs) ids.add(c.id);
  let current = nodes;
  for (const id of ids) {
    const conf = config.checks.get(id);
    const after = conf?.after ?? BUILTIN_AFTER.get(id);
    if (after === undefined) continue;
    const pairs: { result: AfterResult; check: PartialCheck }[] = [];
    for (const n of current) {
      for (const c of [...n.any, ...n.all, ...n.none]) {
        if (c.id !== id) continue;
        pairs.push({ check: c, result: { id, data: c.data, result: c.result, relatedNodes: c.relatedNodes, node: n.node } });
      }
    }
    const kept = after(pairs.map((p) => p.result), conf?.options ?? null);
    if (!Array.isArray(kept)) throw new TypeError(`glance: the after step of check ${id} must return an array`);
    const keep = new Map(pairs.filter((p) => kept.includes(p.result)).map((p) => [p.check, settle(p.check, p.result)]));
    current = current.flatMap((n) => {
      const cut = (cs: PartialCheck[]): PartialCheck[] => cs.flatMap((c) => {
        if (c.id !== id) return [c];
        const k = keep.get(c);
        return k === undefined ? [] : [k];
      });
      const next = { ...n, any: cut(n.any), all: cut(n.all), none: cut(n.none) };
      const emptied = next.any.length + next.all.length + next.none.length === 0
        && n.any.length + n.all.length + n.none.length > 0;
      return emptied ? [] : [next];
    });
  }
  return current;
}

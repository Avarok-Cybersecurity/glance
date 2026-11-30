// The aggregation request the core reads (crates/glance-a11y/src/engine/external.rs): one flat
// Uint32Array, `[rules, (reviewOnFail 0|1, nodes, (checks, code*)*)*]`, the checks of a node in
// list order any, all, none. A check's code is its index in the core's own table
// (`aggregateCodes`), so the encoding has one source.
import type { Engine } from '../api/core-types.js';
import type { Impact } from '../generated/rules.js';
import type { PartialNode } from './types.js';

type Group = 'any' | 'all' | 'none';
const GROUPS: readonly Group[] = ['any', 'all', 'none'];

interface CodeEntry {
  group: Group;
  result: boolean | null;
  impact: Impact | null;
}

export interface RuleToAggregate {
  reviewOnFail: boolean;
  nodes: readonly PartialNode[];
  /** The effective impact of one of the rule's checks. */
  impact: (checkId: string) => Impact | null;
}

const key = (group: Group, result: boolean | null, impact: Impact | null): string => `${group} ${String(result)} ${String(impact)}`;

const tables = new WeakMap<Engine, Map<string, number>>();

function table(engine: Engine): Map<string, number> {
  let t = tables.get(engine);
  if (t === undefined) {
    t = new Map((JSON.parse(engine.aggregateCodes()) as CodeEntry[]).map((c, i) => [key(c.group, c.result, c.impact), i]));
    tables.set(engine, t);
  }
  return t;
}

export function aggregateRequest(engine: Engine, rules: readonly RuleToAggregate[]): Uint32Array {
  const codes = table(engine);
  const words: number[] = [rules.length];
  for (const r of rules) {
    words.push(r.reviewOnFail ? 1 : 0, r.nodes.length);
    for (const n of r.nodes) {
      words.push(n.any.length + n.all.length + n.none.length);
      for (const g of GROUPS) {
        for (const c of n[g]) {
          const code = codes.get(key(g, c.result ?? null, r.impact(c.id)));
          if (code === undefined) throw new Error(`glance: no aggregation code for check ${c.id} (${g})`);
          words.push(code);
        }
      }
    }
  }
  return Uint32Array.from(words);
}

// The packed aggregation request, encoded here and read by the real core (no stand-in engine):
// every check value and impact reaches the core as sent, in list order any, all, none.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import * as glue from '../wasm-pkg/glance_wasm.js';
import type { Engine } from '../src/api/core-types.js';
import { aggregateRequest } from '../src/frames/aggregate-request.js';
import type { PartialCheck, PartialNode } from '../src/frames/types.js';
import type { Impact } from '../src/generated/rules.js';

glue.initSync({ module: readFileSync(resolve(import.meta.dirname, '../wasm-pkg/glance_wasm_bg.wasm')) });
const engine = glue as unknown as Engine;

const c = (id: string, result?: boolean): PartialCheck => (result === undefined ? { id, data: null, relatedNodes: [] } : { id, data: null, result, relatedNodes: [] });
const node = (any: PartialCheck[], all: PartialCheck[], none: PartialCheck[]): PartialNode =>
  ({ any, all, none, node: { selector: [], source: null, xpath: [], ancestry: [], nodeIndexes: [0], fromFrame: false } });
const impacts: Record<string, Impact | null> = { a: 'minor', b: 'critical', n: null };

function aggregate(nodes: PartialNode[], reviewOnFail = false): { result: string; impact: string | null; violations: { index: number; impact: string | null; listed: number[][] }[]; incomplete: { index: number }[] } {
  const req = aggregateRequest(engine, [{ reviewOnFail, nodes, impact: (id) => impacts[id] ?? null }]);
  return (JSON.parse(engine.aggregate(req, 'null')) as { rules: never[] }).rules[0] as never;
}

describe('aggregateRequest', () => {
  it('packs rules, nodes and check counts around one code per check', () => {
    const req = aggregateRequest(engine, [
      { reviewOnFail: true, nodes: [node([c('a', true)], [c('b', false), c('n')], [])], impact: () => null },
      { reviewOnFail: false, nodes: [], impact: () => null },
    ]);
    expect([...req.slice(0, 4)]).toEqual([2, 1, 1, 3]);
    expect([...req.slice(7)]).toEqual([0, 0]);
    expect(req.length).toBe(9);
  });

  it('carries each list, value and impact to the core', () => {
    const r = aggregate([node([], [c('a', true)], []), node([], [c('a', false), c('b', false)], [c('n', true)])]);
    expect(r.result).toBe('failed');
    expect(r.impact).toBe('critical');
    expect(r.violations).toEqual([{ index: 1, impact: 'critical', listed: [[], [0, 1], [0]] }]);
  });

  it('sends an absent result as cannot-tell, and reviewOnFail as set', () => {
    expect(aggregate([node([c('n')], [], [])]).incomplete).toHaveLength(1);
    expect(aggregate([node([], [c('a', false)], [])], true).result).toBe('cantTell');
  });

  it('refuses an impact the core has no code for', () => {
    const bad = [{ reviewOnFail: false, nodes: [node([c('x', true)], [], [])], impact: () => 'huge' as Impact }];
    expect(() => aggregateRequest(engine, bad)).toThrow(/no aggregation code for check x/);
  });
});

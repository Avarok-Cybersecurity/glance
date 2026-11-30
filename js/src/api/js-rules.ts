// Rules evaluated in the API layer (api-configure.md, rules): custom rules over the elements
// their selector matches in the flattened tree, and built-in rules whose check list holds JS
// checks, over the nodes the core found the rule applies to. Values are classified when the
// partial results are finished, by the core's own aggregation.
import { querySelectorAll } from '../utils/selector.js';
import type { CheckOverride, Config, EffectiveRule } from './config.js';
import type { CoreEvaluated, Engine } from './core-types.js';
import { evaluateJsCheck } from './js-checks.js';
import type { CollectedPass } from '../frames/local.js';
import { errorNode, partialCheck } from '../frames/from-core.js';
import { partialRule, type PartialCheck, type PartialNode, type PartialRule } from '../frames/types.js';

export interface JsRuleDeps {
  config: Config;
  engine: Engine;
  page: boolean;
  /** Raw values the core computed for built-in rules evaluated here (CoreRule.evaluated). */
  coreEvaluated: ReadonlyMap<string, CoreEvaluated[]>;
  /** The run's `checks` option, by check id. */
  checks: ReadonlyMap<string, CheckOverride>;
}

class RuleFailure extends Error {
  constructor(readonly cause: unknown, readonly method: string, readonly row: number) {
    super('rule failure');
  }
}

function errorParts(e: unknown): { name: string; message: string; stack: string } {
  if (e instanceof Error) return { name: e.name, message: e.message, stack: e.stack ?? `${e.name}: ${e.message}` };
  return { name: 'Error', message: String(e), stack: `Error: ${String(e)}` };
}

function candidates(deps: JsRuleDeps, pass: CollectedPass, rule: EffectiveRule): number[] {
  if (rule.builtin !== null) return (deps.coreEvaluated.get(rule.id) ?? []).map((e) => e.node);
  const custom = rule.custom;
  if (custom === null) throw new Error(`glance: rule ${rule.id} has no definition`);
  const tree = pass.tree();
  const ctx = pass.collected.tables.nodes.ctx;
  let rows = querySelectorAll(tree.root, custom.selector).map((v) => v.row).filter((r) => ctx[r] === 1);
  if (custom.excludeHidden && rows.length > 0) {
    const hidden = deps.engine.hidden(pass.packed, Uint32Array.from(rows), pass.host);
    rows = rows.filter((_, i) => hidden[i] === 0);
  }
  const matches = custom.matches;
  if (matches === null) return rows;
  return rows.filter((r) => {
    const v = tree.byRow.get(r);
    if (v === undefined) throw new Error(`glance: row ${r} has no virtual node`);
    try {
      return Boolean(matches(pass.collected.nodes[r] as Element, v));
    } catch (e) {
      throw new RuleFailure(e, '#matches', r);
    }
  });
}

async function nodeChecks(
  deps: JsRuleDeps, pass: CollectedPass, rule: EffectiveRule, row: number, core: CoreEvaluated | undefined,
): Promise<{ group: 'any' | 'all' | 'none'; check: PartialCheck; related: Element[]; relatedRows: number[] }[]> {
  const out: { group: 'any' | 'all' | 'none'; check: PartialCheck; related: Element[]; relatedRows: number[] }[] = [];
  const el = pass.collected.nodes[row] as Element;
  const vnode = pass.tree().byRow.get(row);
  if (vnode === undefined) throw new Error(`glance: row ${row} has no virtual node`);
  for (const ref of rule.checks) {
    const own = deps.config.checks.get(ref.id);
    const conf = own === undefined && !deps.checks.has(ref.id) ? undefined : { ...own, ...deps.checks.get(ref.id) };
    if (conf?.enabled === false) continue;
    if (!deps.config.isJsCheck(ref.id)) {
      const k = core?.checks.find((c) => c.id === ref.id);
      if (k === undefined) continue;
      const check = partialCheck(ref.id, k.data, k.result, []);
      out.push({ group: ref.group, check, related: [], relatedRows: k.related.map((r) => r.node) });
      continue;
    }
    const fn = conf?.evaluate;
    try {
      if (fn === undefined) throw new Error(`check ${ref.id} has no evaluate function`);
      const options = rule.custom?.checkOptions.has(ref.id) ? rule.custom.checkOptions.get(ref.id) : conf?.options ?? null;
      const v = await evaluateJsCheck(fn, el, options, vnode);
      out.push({ group: ref.group, check: partialCheck(ref.id, v.data, v.result, []), related: v.related, relatedRows: [] });
    } catch (e) {
      throw new RuleFailure(e, `${ref.id}#evaluate`, row);
    }
  }
  return out;
}

async function evaluateRule(deps: JsRuleDeps, pass: CollectedPass, rule: EffectiveRule): Promise<PartialRule> {
  try {
    const rows = candidates(deps, pass, rule);
    const core = new Map((deps.coreEvaluated.get(rule.id) ?? []).map((e) => [e.node, e]));
    const evaluated = [];
    for (const row of rows) evaluated.push({ row, checks: await nodeChecks(deps, pass, rule, row, core.get(row)) });
    const wanted = new Set<number>(rows);
    for (const n of evaluated) {
      for (const c of n.checks) {
        for (const r of c.relatedRows) wanted.add(r);
        for (const e of c.related) { const r = pass.collected.rows.get(e); if (r !== undefined) wanted.add(r); }
      }
    }
    const order = [...wanted];
    const specs = new Map(pass.spec(order).map((s, i) => [order[i] as number, s]));
    const nodes: PartialNode[] = evaluated.map((n) => {
      const lists: Pick<PartialNode, 'any' | 'all' | 'none'> = { any: [], all: [], none: [] } satisfies Record<string, PartialCheck[]>;
      for (const c of n.checks) {
        const rel = [...c.relatedRows, ...c.related.flatMap((e) => { const r = pass.collected.rows.get(e); return r === undefined ? [] : [r]; })];
        lists[c.group].push({ ...c.check, relatedNodes: rel.map((r) => specs.get(r) as NonNullable<ReturnType<typeof specs.get>>) });
      }
      return { ...lists, node: specs.get(n.row) as NonNullable<ReturnType<typeof specs.get>> };
    });
    return partialRule(rule.id, rule.pageLevel, nodes);
  } catch (e) {
    if (!(e instanceof RuleFailure)) throw e;
    const parts = errorParts(e.cause);
    const message = `${parts.message} Skipping ${rule.id} rule.`;
    const [spec] = pass.spec([e.row]);
    if (spec === undefined) throw new Error(`glance: no element for row ${e.row}`);
    const out = partialRule(rule.id, rule.pageLevel, [errorNode(spec)]);
    out.error = { name: parts.name, message, method: e.method, stack: parts.stack };
    return out;
  }
}

export async function evaluateJsRules(deps: JsRuleDeps, pass: CollectedPass, rules: readonly EffectiveRule[]): Promise<PartialRule[]> {
  const out: PartialRule[] = [];
  for (const r of rules) {
    if (r.pageLevel && !deps.page) continue;
    out.push(await evaluateRule(deps, pass, r));
  }
  return out;
}

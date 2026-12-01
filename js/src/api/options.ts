// Run options (docs/spec/options-run.md): runOnly normalisation, the `rules` overrides and rule
// selection. Pure functions of the options and the effective registry.
import type { CheckOverride, EffectiveRule } from './config.js';

export interface RunOnly {
  type: 'rule' | 'tag';
  values: string[];
}

export type RunOptions = Record<string, unknown> & { runOnly?: unknown; rules?: unknown; fast?: unknown };

const NON_EMPTY = 'runOnly.values must be a non-empty array';

function normalizeRunOnly(runOnly: unknown, ruleIds: ReadonlySet<string>): RunOnly | undefined {
  if (typeof runOnly === 'string') {
    return { type: ruleIds.has(runOnly) ? 'rule' : 'tag', values: [runOnly] };
  }
  if (Array.isArray(runOnly)) {
    if (runOnly.length === 0) throw new Error(NON_EMPTY);
    const values = runOnly.map(String);
    const known = values.filter((v) => ruleIds.has(v)).length;
    if (known > 0 && known < values.length) throw new Error('runOnly cannot be both rules and tags');
    return { type: known > 0 ? 'rule' : 'tag', values };
  }
  if (typeof runOnly === 'object' && runOnly !== null) {
    const o = runOnly as { type?: unknown; values?: unknown };
    const type = o.type === 'rule' || o.type === 'rules' ? 'rule' : o.type === 'tag' || o.type === 'tags' ? 'tag' : null;
    if (type === null) throw new Error(`Unknown runOnly type '${String(o.type)}'`);
    if (!Array.isArray(o.values) || o.values.length === 0) throw new Error(NON_EMPTY);
    const values = o.values.map(String);
    if (type === 'rule') {
      for (const v of values) if (!ruleIds.has(v)) throw new Error(`unknown rule \`${v}\` in options.runOnly`);
    }
    return { type, values };
  }
  return undefined;
}

/** axe.utils.normalizeRunOptions: runOnly in object form; throws the run option errors. */
export function normalizeRunOptions(options: RunOptions, ruleIds: ReadonlySet<string>): RunOptions {
  const out: RunOptions = { ...options };
  if ('runOnly' in options) {
    const r = normalizeRunOnly(options.runOnly, ruleIds);
    if (r !== undefined) out.runOnly = r;
  }
  if (typeof options.rules === 'object' && options.rules !== null) {
    for (const id of Object.keys(options.rules)) {
      if (!ruleIds.has(id)) throw new Error(`unknown rule \`${id}\` in options.rules`);
    }
  }
  fastMode(options);
  return out;
}

/** The glance-only `fast` option (options-run.md): `true` lets rules make the trades listed in
 * docs/COMPAT.md (Fast mode); absent or `undefined` is exact mode; anything else throws. */
export function fastMode(o: RunOptions): boolean {
  if (o.fast === undefined) return false;
  if (typeof o.fast !== 'boolean') throw new Error('options.fast must be a boolean');
  return o.fast;
}

function ruleToggles(rules: unknown): Map<string, boolean> {
  const m = new Map<string, boolean>();
  if (typeof rules !== 'object' || rules === null) return m;
  for (const [id, v] of Object.entries(rules)) {
    const enabled = typeof v === 'object' && v !== null ? (v as { enabled?: unknown }).enabled : undefined;
    if (typeof enabled === 'boolean') m.set(id, enabled);
  }
  return m;
}

/** The rules a run executes, in registry order. */
export function selectRules(normalized: RunOptions, registry: readonly EffectiveRule[]): EffectiveRule[] {
  const runOnly = normalized.runOnly as RunOnly | undefined;
  const toggles = ruleToggles(normalized.rules);
  if (runOnly !== undefined && typeof runOnly === 'object' && runOnly.type === 'rule') {
    return registry.filter((r) => runOnly.values.includes(r.id));
  }
  let base: (r: EffectiveRule) => boolean = (r) => r.enabled;
  if (runOnly !== undefined && typeof runOnly === 'object' && runOnly.type === 'tag') {
    const tags = runOnly.values;
    const gate = (tag: string, r: EffectiveRule): boolean => !r.tags.includes(tag) || tags.includes(tag);
    base = (r) => r.tags.some((t) => tags.includes(t)) && gate('experimental', r) && gate('deprecated', r);
  }
  return registry.filter((r) => toggles.get(r.id) ?? base(r));
}

/** Frame options with the defaults options-run.md defines. */
export function frameWaits(o: RunOptions): { iframes: boolean; pingWaitTime: number; frameWaitTime: number } {
  const num = (v: unknown, def: number): number => (typeof v === 'number' && Number.isFinite(v) && v >= 0 ? v : def);
  return {
    iframes: o.iframes !== false,
    pingWaitTime: num(o.pingWaitTime, 500),
    frameWaitTime: num(o.frameWaitTime, 60000),
  };
}

const GROUP_NAMES = ['violations', 'incomplete', 'passes', 'inapplicable'];

/** `resultTypes` as the core takes it: the known group names, or null to keep every node. */
export function resultTypes(o: RunOptions): string[] | null {
  return Array.isArray(o.resultTypes)
    ? o.resultTypes.filter((g): g is string => typeof g === 'string' && GROUP_NAMES.includes(g))
    : null;
}

/** The run's `checks` option: per check id, an `enabled` flag and/or replacement `options`. */
export function runCheckOverrides(checks: unknown): Map<string, CheckOverride> {
  const m = new Map<string, CheckOverride>();
  if (typeof checks !== 'object' || checks === null) return m;
  for (const [id, v] of Object.entries(checks)) {
    if (typeof v !== 'object' || v === null) continue;
    const o: CheckOverride = {};
    const { enabled } = v as { enabled?: unknown };
    if (typeof enabled === 'boolean') o.enabled = enabled;
    if ('options' in v) o.options = (v as { options: unknown }).options;
    m.set(id, o);
  }
  return m;
}

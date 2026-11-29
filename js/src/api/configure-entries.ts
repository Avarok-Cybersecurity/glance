// The `checks` and `rules` entries of configure() (api-configure.md): overrides of built-ins and
// custom checks and rules with JS functions. Each entry changes only the fields it gives.
import type { CheckGroup, Impact } from '../generated/rules.js';
import type { CheckRef, Config } from './config.js';
import type { AfterFn, CheckMessagesIn, CustomRule, EvaluateFn, MatchesFn } from './custom-types.js';
import { BUILTIN_RULES, RULES_FILE } from './meta.js';

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const IMPACTS: readonly string[] = ['minor', 'moderate', 'serious', 'critical'];
const GROUPS: readonly CheckGroup[] = ['any', 'all', 'none'];
const impactOf = (v: unknown): Impact | undefined => (typeof v === 'string' && IMPACTS.includes(v) ? (v as Impact) : undefined);

function unsupported(what: string): Error {
  return new Error(`glance does not support ${what} yet`);
}

/** A function, or the id of a built-in function: glance's are compiled into the core. */
function fnOf<F>(v: unknown): F | undefined {
  if (v === undefined) return undefined;
  if (typeof v === 'function') return v as F;
  if (typeof v === 'string') throw new ReferenceError(`Function ID does not exist in the metadata-function-map: ${v}`);
  throw new TypeError(`glance: expected a function, got ${typeof v}`);
}

export function parseCheck(config: Config, entry: Obj): void {
  const id = String(entry.id);
  if ('matches' in entry) throw unsupported(`check \`matches\` (\`${id}\`)`);
  const prev = config.checks.get(id) ?? { id };
  const next = { ...prev };
  const evaluate = fnOf<EvaluateFn>(entry.evaluate);
  if (evaluate !== undefined) next.evaluate = evaluate;
  const after = fnOf<AfterFn>(entry.after);
  if (after !== undefined) next.after = after;
  if (typeof entry.enabled === 'boolean') next.enabled = entry.enabled;
  if ('options' in entry) next.options = entry.options;
  if (isObj(entry.metadata)) {
    const impact = impactOf(entry.metadata.impact);
    if (impact !== undefined) next.impact = impact;
    if (isObj(entry.metadata.messages)) next.messages = { ...prev.messages, ...(entry.metadata.messages as CheckMessagesIn) };
  }
  config.checks.set(id, next);
}

/** `any`/`all`/`none` lists: check ids, or `{ id, options }`. */
function lists(entry: Obj, current: readonly CheckRef[], options: Map<string, unknown> | null): CheckRef[] | undefined {
  if (!GROUPS.some((g) => g in entry)) return undefined;
  return GROUPS.flatMap((g) => {
    const given = entry[g];
    if (!Array.isArray(given)) return current.filter((c) => c.group === g);
    return given.map((item): CheckRef => {
      if (typeof item === 'string') return { id: item, group: g };
      if (isObj(item) && typeof item.id === 'string') {
        if ('options' in item) {
          if (options === null) throw unsupported(`per-rule check options on built-in rules (\`${item.id}\`)`);
          options.set(item.id, item.options);
        }
        return { id: item.id, group: g };
      }
      throw new TypeError(`glance: invalid check reference ${JSON.stringify(item)}`);
    });
  });
}

function metadata(entry: Obj): { description?: string; help?: string; helpUrl?: string } {
  const m = isObj(entry.metadata) ? entry.metadata : {};
  const out: { description?: string; help?: string; helpUrl?: string } = {};
  if (typeof m.description === 'string') out.description = m.description;
  if (typeof m.help === 'string') out.help = m.help;
  if (typeof m.helpUrl === 'string') out.helpUrl = m.helpUrl;
  return out;
}

function builtinOverride(config: Config, entry: Obj, id: string): void {
  for (const k of ['selector', 'matches', 'excludeHidden', 'pageLevel']) {
    if (k in entry) throw unsupported(`overriding \`${k}\` of built-in rule \`${id}\` (it is compiled into the core)`);
  }
  const o = { ...config.rules.get(id), ...metadata(entry) };
  if (typeof entry.enabled === 'boolean') o.enabled = entry.enabled;
  const impact = impactOf(entry.impact);
  if (impact !== undefined) o.impact = impact;
  if (Array.isArray(entry.tags)) o.tags = entry.tags.map(String);
  if (typeof entry.reviewOnFail === 'boolean') o.reviewOnFail = entry.reviewOnFail;
  const current = config.effectiveRules().find((r) => r.id === id)?.checks ?? [];
  const checks = lists(entry, current, null);
  if (checks !== undefined) o.checks = checks;
  config.rules.set(id, o);
}

function customRule(config: Config, entry: Obj, id: string): void {
  const prev: CustomRule = config.customRules.get(id) ?? {
    id, selector: '*', excludeHidden: true, enabled: true, pageLevel: false, checks: [], checkOptions: new Map(),
    tags: [], matches: null, impact: null, reviewOnFail: false, actIds: [],
    description: undefined, help: undefined, helpUrl: undefined,
  };
  const r: CustomRule = { ...prev, checkOptions: new Map(prev.checkOptions) };
  if (typeof entry.selector === 'string') r.selector = entry.selector;
  if (typeof entry.excludeHidden === 'boolean') r.excludeHidden = entry.excludeHidden;
  if (typeof entry.enabled === 'boolean') r.enabled = entry.enabled;
  if (typeof entry.pageLevel === 'boolean') r.pageLevel = entry.pageLevel;
  if (typeof entry.reviewOnFail === 'boolean') r.reviewOnFail = entry.reviewOnFail;
  if (Array.isArray(entry.tags)) r.tags = entry.tags.map(String);
  if (Array.isArray(entry.actIds)) r.actIds = entry.actIds.map(String);
  const impact = impactOf(entry.impact);
  if (impact !== undefined) r.impact = impact;
  const matches = fnOf<MatchesFn>(entry.matches);
  if (matches !== undefined) r.matches = matches;
  Object.assign(r, metadata(entry));
  const checks = lists(entry, r.checks, r.checkOptions);
  if (checks !== undefined) r.checks = checks;
  config.customRules.set(id, r);
}

/** Applies one rule entry; returns its id. */
export function parseRule(config: Config, entry: Obj): string {
  const id = String(entry.id);
  if (BUILTIN_RULES.some((r) => r.id === id)) builtinOverride(config, entry, id);
  else if (RULES_FILE.rules.some((r) => r.id === id)) throw unsupported(`rule \`${id}\` (not implemented)`);
  else customRule(config, entry, id);
  return id;
}

// axe.configure (docs/spec/api-configure.md). Changes the current window's configuration; calls
// accumulate. What glance cannot honour yet (custom rules and checks, standards, locale) throws
// instead of being silently ignored (docs/COMPAT.md).
import type { Impact } from '../generated/rules.js';
import type { CheckOverride, Config, RuleOverride } from './config.js';
import { AXE_VERSION, BUILTIN_RULES, RULES_FILE } from './meta.js';

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const IMPACTS: readonly string[] = ['minor', 'moderate', 'serious', 'critical'];
const RULE_FIELDS = new Set(['id', 'enabled', 'impact', 'tags', 'reviewOnFail', 'metadata']);
const CHECK_FIELDS = new Set(['id', 'enabled', 'options']);

function unsupported(what: string): Error {
  return new Error(`glance does not support ${what} yet`);
}

function parseVersion(v: string): [number, number, number, boolean] | null {
  const m = /^(\d+)\.(\d+)\.(\d+)(-.+)?$/.exec(v);
  return m === null ? null : [Number(m[1]), Number(m[2]), Number(m[3]), m[4] !== undefined];
}

/** Compatible iff same major and not newer than the current version; a pre-release is not. */
export function checkVersion(v: string): void {
  const want = parseVersion(v);
  const have = parseVersion(AXE_VERSION);
  if (want === null || have === null) throw new Error(`Invalid configured version ${v}`);
  const newer = want[1] > have[1] || (want[1] === have[1] && want[2] > have[2]);
  const sameAsPre = want[1] === have[1] && want[2] === have[2] && want[3];
  if (want[0] !== have[0] || newer || sameAsPre) {
    throw new Error(`Configured version ${v} is not compatible with current axe version ${AXE_VERSION}`);
  }
}

function ruleOverride(entry: Obj): [string, RuleOverride] {
  const id = String(entry.id);
  if (!BUILTIN_RULES.some((r) => r.id === id)) throw unsupported(`custom rules (\`${id}\`)`);
  for (const k of Object.keys(entry)) if (!RULE_FIELDS.has(k)) throw unsupported(`rule field \`${k}\``);
  const o: RuleOverride = {};
  if (typeof entry.enabled === 'boolean') o.enabled = entry.enabled;
  if (typeof entry.impact === 'string' && IMPACTS.includes(entry.impact)) o.impact = entry.impact as Impact;
  if (Array.isArray(entry.tags)) o.tags = entry.tags.map(String);
  if (typeof entry.reviewOnFail === 'boolean') o.reviewOnFail = entry.reviewOnFail;
  if (isObj(entry.metadata)) {
    const m = entry.metadata;
    if (typeof m.description === 'string') o.description = m.description;
    if (typeof m.help === 'string') o.help = m.help;
    if (typeof m.helpUrl === 'string') o.helpUrl = m.helpUrl;
  }
  return [id, o];
}

function checkOverride(entry: Obj): [string, CheckOverride] {
  const id = String(entry.id);
  if (!(id in RULES_FILE.checks)) throw unsupported(`custom checks (\`${id}\`)`);
  for (const k of Object.keys(entry)) if (!CHECK_FIELDS.has(k)) throw unsupported(`check field \`${k}\``);
  const o: CheckOverride = {};
  if (typeof entry.enabled === 'boolean') o.enabled = entry.enabled;
  if ('options' in entry) o.options = entry.options;
  return [id, o];
}

export function configure(config: Config, spec: unknown): void {
  if (spec === undefined || spec === null) {
    throw new TypeError(`Cannot read properties of ${String(spec)} (reading 'reporter')`);
  }
  if (!isObj(spec)) return;
  if ('standards' in spec) throw new Error('glance does not support standards overrides yet');
  if ('locale' in spec) throw unsupported('locale');
  const version = spec.axeVersion ?? spec.ver;
  if (typeof version === 'string') checkVersion(version);
  if (typeof spec.reporter === 'string' || typeof spec.reporter === 'function') {
    config.reporter = spec.reporter as Config['reporter'];
  }
  if (typeof spec.branding === 'string') config.application = spec.branding;
  if (isObj(spec.branding)) {
    if (typeof spec.branding.brand === 'string') config.brand = spec.branding.brand;
    if (typeof spec.branding.application === 'string') config.application = spec.branding.application;
  }
  if ('allowedOrigins' in spec) {
    const origins = spec.allowedOrigins;
    if (!Array.isArray(origins)) throw new TypeError('Allowed origins property must be an array');
    if (origins.includes('*')) throw new Error('"*" is not allowed. Use "<unsafe_all_origins>" instead');
    config.allowedOrigins = origins.map(String);
  }
  if (typeof spec.noHtml === 'boolean') config.noHtml = spec.noHtml;
  const checks: unknown[] = Array.isArray(spec.checks) ? spec.checks : [];
  const rules: unknown[] = Array.isArray(spec.rules) ? spec.rules : [];
  const parsedChecks = checks.map((c) => {
    if (!isObj(c) || !('id' in c)) {
      throw new TypeError(`Configured check ${JSON.stringify(c)} is invalid. Checks must be an object with at least an id property`);
    }
    return checkOverride(c);
  });
  const parsedRules = rules.map((r) => {
    if (!isObj(r) || !('id' in r)) {
      throw new TypeError(`Configured rule ${JSON.stringify(r)} is invalid. Rules must be an object with at least an id property`);
    }
    return ruleOverride(r);
  });
  for (const [id, o] of parsedChecks) config.checks.set(id, { ...config.checks.get(id), ...o });
  for (const [id, o] of parsedRules) config.rules.set(id, { ...config.rules.get(id), ...o });
  if (spec.disableOtherRules === true) {
    const named = new Set(parsedRules.map(([id]) => id));
    for (const r of BUILTIN_RULES) {
      if (!named.has(r.id)) config.rules.set(r.id, { ...config.rules.get(r.id), enabled: false });
    }
  }
}

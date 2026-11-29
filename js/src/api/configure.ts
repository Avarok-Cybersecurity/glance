// axe.configure (docs/spec/api-configure.md). Changes the current window's configuration; calls
// accumulate. What glance cannot honour (standards) throws instead of being silently ignored
// (docs/COMPAT.md).
import type { Config } from './config.js';
import { AXE_VERSION, RULES_FILE } from './meta.js';

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);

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

import { parseCheck, parseRule } from './configure-entries.js';

export function configure(config: Config, spec: unknown): void {
  if (spec === undefined || spec === null) {
    throw new TypeError(`Cannot read properties of ${String(spec)} (reading 'reporter')`);
  }
  if (!isObj(spec)) return;
  if ('standards' in spec) throw new Error('glance does not support standards overrides yet');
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
  for (const c of checks) {
    if (!isObj(c) || !('id' in c)) {
      throw new TypeError(`Configured check ${JSON.stringify(c)} is invalid. Checks must be an object with at least an id property`);
    }
  }
  for (const r of rules) {
    if (!isObj(r) || !('id' in r)) {
      throw new TypeError(`Configured rule ${JSON.stringify(r)} is invalid. Rules must be an object with at least an id property`);
    }
  }
  for (const c of checks as Obj[]) parseCheck(config, c);
  const named = (rules as Obj[]).map((r) => parseRule(config, r));
  if (spec.disableOtherRules === true) {
    for (const r of config.effectiveRules()) {
      if (named.includes(r.id)) continue;
      const custom = config.customRules.get(r.id);
      if (custom !== undefined) custom.enabled = false;
      else config.rules.set(r.id, { ...config.rules.get(r.id), enabled: false });
    }
  }
  if ('locale' in spec) {
    const ruleIds = new Set([...RULES_FILE.rules.map((r) => r.id), ...config.customRules.keys()]);
    const checkIds = new Set([...Object.keys(RULES_FILE.checks), ...config.checks.keys()]);
    config.locale.apply(spec.locale, ruleIds, checkIds);
  }
}

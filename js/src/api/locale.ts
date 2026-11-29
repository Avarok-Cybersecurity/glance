// configure({ locale }) and resetLocale (api-configure.md): strings applied over glance's own
// messages, keyed by rule id and check id, with the same template syntax.
import type { MessageTemplate } from '../generated/rules.js';
import type { CheckMessagesIn } from './custom-types.js';

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);

export interface RuleText {
  description?: string;
  help?: string;
}

function template(where: string, v: unknown): MessageTemplate {
  if (typeof v === 'string') return v;
  if (isObj(v) && Object.values(v).every((x) => typeof x === 'string')) return v as Record<string, string>;
  throw new TypeError(`Locale ${where} must be a string or an object of strings`);
}

/** `failureSummaries.any` and `.none`: a header string, or `{ failureMessage }`. */
function summary(v: unknown): string | undefined {
  if (typeof v === 'string') return v;
  if (isObj(v) && typeof v.failureMessage === 'string') return v.failureMessage;
  return undefined;
}

export class Locale {
  private rules = new Map<string, RuleText>();
  private checks = new Map<string, CheckMessagesIn>();
  private summaries: { any?: string; all?: string } = {};
  lang: string | undefined = undefined;

  reset(): void {
    this.rules = new Map();
    this.checks = new Map();
    this.summaries = {};
    this.lang = undefined;
  }

  /** Validates everything first, then merges over what earlier locales set. */
  apply(locale: unknown, knownRules: ReadonlySet<string>, knownChecks: ReadonlySet<string>): void {
    if (!isObj(locale)) return;
    const rules = isObj(locale.rules) ? locale.rules : {};
    const checks = isObj(locale.checks) ? locale.checks : {};
    for (const id of Object.keys(rules)) {
      if (!knownRules.has(id)) throw new Error(`Locale provided for unknown rule: "${id}"`);
    }
    for (const id of Object.keys(checks)) {
      if (!knownChecks.has(id)) throw new Error(`Locale provided for unknown check: "${id}"`);
    }
    const newRules = Object.entries(rules).map(([id, v]): [string, RuleText] => {
      const t: RuleText = {};
      if (isObj(v) && typeof v.description === 'string') t.description = v.description;
      if (isObj(v) && typeof v.help === 'string') t.help = v.help;
      return [id, t];
    });
    const newChecks = Object.entries(checks).map(([id, v]): [string, CheckMessagesIn] => {
      const m: CheckMessagesIn = {};
      for (const k of ['pass', 'fail', 'incomplete'] as const) {
        if (isObj(v) && k in v) m[k] = template(`check "${id}" ${k}`, v[k]);
      }
      return [id, m];
    });
    const fs = isObj(locale.failureSummaries) ? locale.failureSummaries : {};
    for (const [id, t] of newRules) this.rules.set(id, { ...this.rules.get(id), ...t });
    for (const [id, m] of newChecks) this.checks.set(id, { ...this.checks.get(id), ...m });
    const any = summary(fs.any);
    const all = summary(fs.none) ?? summary(fs.all);
    if (any !== undefined) this.summaries.any = any;
    if (all !== undefined) this.summaries.all = all;
    if (typeof locale.lang === 'string') this.lang = locale.lang;
  }

  rule(id: string): RuleText | undefined {
    return this.rules.get(id);
  }

  check(id: string): CheckMessagesIn | undefined {
    return this.checks.get(id);
  }

  failureSummary(which: 'any' | 'all'): string | undefined {
    return this.summaries[which];
  }
}

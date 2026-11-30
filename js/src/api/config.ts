// The engine configuration of this window: rules.json defaults plus configure() overrides,
// custom rules and checks, and the locale.
import type { CheckGroup, Impact, RuleEntry } from '../generated/rules.js';
import type { CustomCheck, CustomRule } from './custom-types.js';
import { Locale } from './locale.js';
import { BUILTIN_RULES, RULES_FILE } from './meta.js';
import type { ResolvedMessages, SummaryHeaders } from './messages.js';
import type { ReporterFn } from './reporter-types.js';

/** Fields configure() may change on a built-in rule. */
/** The run's `checks` option for one check (options-run.md). */
export interface CheckOverride {
  enabled?: boolean;
  options?: unknown;
}

export interface RuleOverride {
  enabled?: boolean;
  impact?: Impact;
  tags?: string[];
  reviewOnFail?: boolean;
  description?: string;
  help?: string;
  helpUrl?: string;
  checks?: CheckRef[];
}

export interface CheckRef {
  id: string;
  group: CheckGroup;
}

/**
 * A rule as it currently behaves. `layer` says who evaluates it: the core (`core`), the API
 * layer's own built-in (`api`, frame-tested), or JS checks over nodes the core or the rule's
 * selector supplies (`js`: custom rules, and built-in rules whose checks include JS ones).
 */
export interface EffectiveRule {
  id: string;
  builtin: RuleEntry | null;
  custom: CustomRule | null;
  layer: 'core' | 'api' | 'js';
  tags: readonly string[];
  actIds: readonly string[];
  impact: Impact | null;
  enabled: boolean;
  reviewOnFail: boolean;
  pageLevel: boolean;
  /** Applies only in the window the run started in (rules.json `topWindowOnly`). */
  topWindowOnly: boolean;
  description: string | undefined;
  help: string | undefined;
  helpUrl: string | undefined;
  checks: readonly CheckRef[];
}

const sameChecks = (a: readonly CheckRef[], b: readonly CheckRef[]): boolean =>
  a.length === b.length && a.every((c, i) => c.id === b[i]?.id && c.group === b[i]?.group);

export class Config {
  brand = 'axe';
  application = 'axeAPI';
  reporter: string | ReporterFn = 'v1';
  noHtml = false;
  allowedOrigins: string[] = ['<same_origin>'];
  readonly rules = new Map<string, RuleOverride>();
  readonly checks = new Map<string, CustomCheck>();
  readonly customRules = new Map<string, CustomRule>();
  readonly locale = new Locale();

  reset(): void {
    this.brand = 'axe';
    this.application = 'axeAPI';
    this.reporter = 'v1';
    this.noHtml = false;
    this.allowedOrigins = ['<same_origin>'];
    this.rules.clear();
    this.checks.clear();
    this.customRules.clear();
    this.locale.reset();
  }

  helpUrl(rule: EffectiveRule): string {
    if (rule.helpUrl !== undefined) return rule.helpUrl;
    const [major, minor] = '4.14.1'.split('.');
    return `https://dequeuniversity.com/rules/${this.brand}/${major}.${minor}/${rule.id}?application=${this.application}`;
  }

  /** A check evaluated in JS: a custom check, a built-in given a function, or an unknown id. */
  isJsCheck(id: string): boolean {
    return typeof this.checks.get(id)?.evaluate === 'function' || !(id in RULES_FILE.checks);
  }

  private builtin(entry: RuleEntry): EffectiveRule {
    const o = this.rules.get(entry.id) ?? {};
    const own: CheckRef[] = entry.checks.map((c) => ({ id: c.id, group: c.group }));
    const checks = o.checks ?? own;
    const js = !sameChecks(checks, own) || checks.some((c) => this.isJsCheck(c.id));
    const text = this.locale.rule(entry.id);
    return {
      id: entry.id,
      builtin: entry,
      custom: null,
      layer: entry.layer === 'api' ? 'api' : js ? 'js' : 'core',
      tags: o.tags ?? entry.tags,
      actIds: entry.actIds,
      impact: o.impact ?? entry.impact,
      enabled: o.enabled ?? entry.enabled,
      reviewOnFail: o.reviewOnFail ?? false,
      pageLevel: entry.pageLevel,
      topWindowOnly: entry.topWindowOnly,
      description: o.description ?? text?.description ?? entry.description,
      help: o.help ?? text?.help ?? entry.help,
      helpUrl: o.helpUrl,
      checks,
    };
  }

  private customRule(r: CustomRule): EffectiveRule {
    const text = this.locale.rule(r.id);
    return {
      id: r.id,
      builtin: null,
      custom: r,
      layer: 'js',
      tags: r.tags,
      actIds: r.actIds,
      impact: r.impact,
      enabled: r.enabled,
      reviewOnFail: r.reviewOnFail,
      pageLevel: r.pageLevel,
      topWindowOnly: false,
      description: text?.description ?? r.description,
      help: text?.help ?? r.help,
      helpUrl: r.helpUrl,
      checks: r.checks,
    };
  }

  /** A check's impact on a rule's nodes: the rule's, else the check's own, else none. */
  checkImpact(rule: EffectiveRule, checkId: string): Impact | null {
    return rule.impact ?? this.checks.get(checkId)?.impact ?? null;
  }

  /** Built-in rules in registry order, then custom rules in the order added. */
  effectiveRules(): EffectiveRule[] {
    const custom = [...this.customRules.values()].map((r) => this.customRule(r));
    return [...BUILTIN_RULES.map((e) => this.builtin(e)), ...custom];
  }

  /** A check's messages: the locale over configured metadata over rules.json. */
  checkMessages(id: string): ResolvedMessages {
    const own = RULES_FILE.checks[id]?.messages;
    const meta = this.checks.get(id)?.messages;
    const loc = this.locale.check(id);
    return {
      pass: loc?.pass ?? meta?.pass ?? own?.pass,
      fail: loc?.fail ?? meta?.fail ?? own?.fail,
      incomplete: loc?.incomplete ?? meta?.incomplete ?? own?.incomplete,
    };
  }

  summaryHeaders(): SummaryHeaders {
    return {
      all: this.locale.failureSummary('all') ?? RULES_FILE.failureSummaries.all,
      any: this.locale.failureSummary('any') ?? RULES_FILE.failureSummaries.any,
    };
  }

  /** A check's enabled flag and options: rules.json, then configure(), then the run's own
   * `checks` option. */
  checkSettings(id: string, run: CheckOverride | undefined): { enabled: boolean; options: unknown } {
    const conf = this.checks.get(id);
    const builtin = RULES_FILE.checks[id];
    if (builtin === undefined && conf === undefined) throw new Error(`glance: no check ${id}`);
    const o: CheckOverride = { ...conf, ...run };
    const options = 'options' in o ? o.options : (builtin?.options ?? null);
    return { enabled: o.enabled ?? true, options };
  }
}

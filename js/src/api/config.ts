// The engine configuration of this window: rules.json defaults plus configure() overrides.
import type { Impact, RuleEntry } from '../generated/rules.js';
import { BUILTIN_RULES, checkEntry } from './meta.js';
import type { ReporterFn } from './reporter-types.js';

export interface RuleOverride {
  enabled?: boolean;
  impact?: Impact;
  tags?: string[];
  reviewOnFail?: boolean;
  description?: string;
  help?: string;
  helpUrl?: string;
}

export interface CheckOverride {
  enabled?: boolean;
  options?: unknown;
}

/** A rule as it currently behaves: rules.json merged with its override. */
export interface EffectiveRule {
  id: string;
  entry: RuleEntry;
  tags: readonly string[];
  impact: Impact;
  enabled: boolean;
  reviewOnFail: boolean;
  description: string;
  help: string;
  helpUrl: string | undefined;
}

export class Config {
  brand = 'axe';
  application = 'axeAPI';
  reporter: string | ReporterFn = 'v1';
  noHtml = false;
  allowedOrigins: string[] = ['<same_origin>'];
  readonly rules = new Map<string, RuleOverride>();
  readonly checks = new Map<string, CheckOverride>();

  reset(): void {
    this.brand = 'axe';
    this.application = 'axeAPI';
    this.reporter = 'v1';
    this.noHtml = false;
    this.allowedOrigins = ['<same_origin>'];
    this.rules.clear();
    this.checks.clear();
  }

  helpUrl(rule: EffectiveRule): string {
    if (rule.helpUrl !== undefined) return rule.helpUrl;
    const [major, minor] = '4.14.1'.split('.');
    return `https://dequeuniversity.com/rules/${this.brand}/${major}.${minor}/${rule.id}?application=${this.application}`;
  }

  effectiveRules(): EffectiveRule[] {
    return BUILTIN_RULES.map((entry) => {
      const o = this.rules.get(entry.id) ?? {};
      return {
        id: entry.id,
        entry,
        tags: o.tags ?? entry.tags,
        impact: o.impact ?? entry.impact,
        enabled: o.enabled ?? entry.enabled,
        reviewOnFail: o.reviewOnFail ?? false,
        description: o.description ?? entry.description,
        help: o.help ?? entry.help,
        helpUrl: o.helpUrl,
      };
    });
  }

  /** A check's settings: rules.json, then configure(), then the run's own `checks` option. */
  checkSettings(id: string, run: CheckOverride | undefined): { enabled: boolean; options: unknown } {
    const o = { ...this.checks.get(id), ...run };
    return { enabled: o.enabled ?? true, options: 'options' in o ? o.options : checkEntry(id).options };
  }
}

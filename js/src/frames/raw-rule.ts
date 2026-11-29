// One merged rule -> the raw reporter format (api-reporters.md): the aggregation's groups,
// listed checks with their rendered messages, and the rule's metadata from this window.
import type { Config, EffectiveRule } from '../api/config.js';
import type { Impact } from '../generated/rules.js';
import { checkMessage, render } from '../api/messages.js';
import { RULES_FILE } from '../api/meta.js';
import type { NodeSpec, RawCheck, RawNode, RawRule, RuleError } from '../api/reporter-types.js';
import type { Outcome, PartialCheck, PartialNode, PartialRule } from './types.js';

const ERROR_OCCURRED = 'error-occurred';

export interface AggregatedNode {
  index: number;
  impact: Impact | null;
  listed?: [number[], number[], number[]];
}

export interface AggregatedRule {
  result: RawRule['result'];
  impact: Impact | null;
  passes: AggregatedNode[];
  incomplete: AggregatedNode[];
  violations: AggregatedNode[];
}

function spec(config: Config, s: NodeSpec): NodeSpec {
  return config.noHtml ? { ...s, source: null } : s;
}

function check(config: Config, rule: EffectiveRule, c: PartialCheck, outcome: Outcome, error: RuleError | undefined): RawCheck {
  const out: RawCheck = { id: c.id, data: c.data, message: '', relatedNodes: c.relatedNodes.map((r) => spec(config, r)) };
  const impact = config.checkImpact(rule, c.id);
  if (impact !== null) out.impact = impact;
  if (c.id === ERROR_OCCURRED) {
    out.data = error === undefined ? null : { ...error };
    out.message = render(RULES_FILE.errorOccurred, out.data);
  } else {
    out.message = checkMessage(config.checkMessages(c.id), outcome, c.data);
  }
  return out;
}

function node(config: Config, rule: EffectiveRule, n: PartialNode, a: AggregatedNode, outcome: Outcome, error: RuleError | undefined): RawNode {
  const pick = (cs: PartialCheck[], gi: number): PartialCheck[] =>
    a.listed === undefined ? cs : (a.listed[gi] ?? []).map((i) => cs[i] as PartialCheck);
  const lists = [pick(n.any, 0), pick(n.all, 1), pick(n.none, 2)].map((cs) => cs.map((c) => check(config, rule, c, outcome, error)));
  return {
    any: lists[0] as RawCheck[],
    all: lists[1] as RawCheck[],
    none: lists[2] as RawCheck[],
    impact: a.impact,
    result: outcome,
    node: spec(config, n.node),
  };
}

export function toRawRule(
  config: Config, rule: EffectiveRule, first: PartialRule, nodes: readonly PartialNode[], agg: AggregatedRule,
): RawRule {
  const error: RuleError | undefined = first.error === undefined ? undefined : {
    message: first.error.message,
    stack: first.error.stack,
    name: first.error.name,
    ruleId: rule.id,
    method: first.error.method,
  };
  const group = (as: AggregatedNode[], outcome: Outcome): RawNode[] =>
    as.map((a) => node(config, rule, nodes[a.index] as PartialNode, a, outcome, error));
  const raw: RawRule = {
    id: rule.id,
    result: agg.result,
    pageLevel: first.pageLevel,
    impact: agg.impact,
    tags: rule.tags,
    description: rule.description,
    help: rule.help,
    helpUrl: config.helpUrl(rule),
    inapplicable: [],
    passes: group(agg.passes, 'passed'),
    incomplete: group(agg.incomplete, 'cantTell'),
    violations: group(agg.violations, 'failed'),
  };
  if (error !== undefined) raw.error = error;
  return raw;
}

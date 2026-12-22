/*
 * Score of a page
 *
 *   Each checked element (node) weighs by impact: critical 10, serious 5, moderate 2, minor 1.
 *   W_fail  = sum of the weights of the failing nodes
 *   W_pass  = sum of the weights of the passing nodes
 *   W_total = W_fail + W_pass
 *   score   = round(100 × (1 − W_fail / W_total))
 *
 *   Nodes the engine could not decide ("needs review") count in neither sum.
 *   A page with no checked nodes has no score.
 *   A page with any failing node scores at most 99.
 *   The site score is the mean of the page scores.
 */
import { TRY, type Impact } from './config.js';
import type { PageResults, RuleOutcome } from './types.js';

export interface TopRule {
  id: string;
  help: string;
  helpUrl: string;
  impact: Impact;
  nodes: number;
  weight: number;
}

export interface PageScore {
  score: number | null;
  wFail: number;
  wTotal: number;
  counts: Record<Impact, number>;
  incompleteNodes: number;
  topRules: TopRule[];
}

/** The weight of a violation rule's nodes, and the violation node count per impact. */
function weighViolation(rule: RuleOutcome, ruleImpact: (ruleId: string) => Impact, counts: Record<Impact, number>): TopRule {
  let weight = 0;
  for (const node of rule.nodes) {
    const impact = node.impact ?? ruleImpact(rule.id);
    counts[impact]++;
    weight += TRY.weights[impact];
  }
  const impact = rule.impact ?? ruleImpact(rule.id);
  return { id: rule.id, help: rule.help, helpUrl: rule.helpUrl, impact, nodes: rule.nodes.length, weight };
}

const byRank = (a: TopRule, b: TopRule): number => b.weight - a.weight || b.nodes - a.nodes || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);

/**
 * Scores one page's results. Violation nodes weigh their own impact, falling back to the rule's
 * impact from `ruleImpact` when they report none; pass nodes carry no impact and weigh the rule's.
 * `ruleImpact` throws for an unknown rule id, and that error propagates.
 */
export function scorePage(results: PageResults, ruleImpact: (ruleId: string) => Impact): PageScore {
  const counts: Record<Impact, number> = { critical: 0, serious: 0, moderate: 0, minor: 0 };
  const weighed = results.violations.map((rule) => weighViolation(rule, ruleImpact, counts));
  const wFail = weighed.reduce((sum, r) => sum + r.weight, 0);
  let wPass = 0;
  for (const rule of results.passes) {
    if (rule.nodes.length > 0) wPass += TRY.weights[ruleImpact(rule.id)] * rule.nodes.length;
  }
  const wTotal = wFail + wPass;
  const incompleteNodes = results.incomplete.reduce((sum, r) => sum + r.nodes.length, 0);
  const topRules = weighed
    .filter((r) => r.nodes > 0)
    .sort(byRank)
    .slice(0, TRY.topRules);
  return { score: scoreFrom(wFail, wTotal), wFail, wTotal, counts, incompleteNodes, topRules };
}

/**
 * round(100 × (1 − f/t)), computed as 100 × (t − f) / t so that integer weights give an exact
 * half where the formula has one (Math.round rounds halves up). A failing page is clamped to 99:
 * rounding must not show a page with a failure as a perfect 100.
 */
function scoreFrom(wFail: number, wTotal: number): number | null {
  if (wTotal === 0) return null;
  const score = Math.round((100 * (wTotal - wFail)) / wTotal);
  return wFail > 0 && score === 100 ? 99 : score;
}

/**
 * The mean of the page scores that exist, rounded; null when no page has one. Pages count equally,
 * not by node weight, so one very long page cannot hide the results of the others.
 */
export function siteScore(pages: readonly PageScore[]): number | null {
  const scores = pages.flatMap((p) => (p.score === null ? [] : [p.score]));
  if (scores.length === 0) return null;
  return Math.round(scores.reduce((a, b) => a + b, 0) / scores.length);
}

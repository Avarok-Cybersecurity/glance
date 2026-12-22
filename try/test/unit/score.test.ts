import { describe, expect, it } from 'vitest';
import { TRY, type Impact } from '../../src/core/config.js';
import { scorePage, siteScore, type PageScore } from '../../src/core/score.js';
import type { PageResults, RuleOutcome } from '../../src/core/types.js';

const IMPACTS: Record<string, Impact> = { 'image-alt': 'critical', 'color-contrast': 'serious', 'heading-order': 'moderate', region: 'minor', label: 'critical' };
const ruleImpact = (id: string): Impact => {
  const impact = IMPACTS[id];
  if (impact === undefined) throw new Error(`unknown rule ${id}`);
  return impact;
};
const rule = (id: string, nodes: Array<Impact | null>, impact: Impact | null = null): RuleOutcome => ({ id, impact, help: `help ${id}`, helpUrl: `https://x/${id}`, nodes: nodes.map((i) => ({ impact: i })) });
const n = (count: number, impact: Impact | null = null): Array<Impact | null> => new Array<Impact | null>(count).fill(impact);
const page = (violations: RuleOutcome[], passes: RuleOutcome[], incomplete: RuleOutcome[] = []): PageResults => ({ violations, passes, incomplete });

describe('scorePage', () => {
  it('weighs nodes by impact', () => {
    expect(TRY.weights).toEqual({ critical: 10, serious: 5, moderate: 2, minor: 1 });
    const s = scorePage(page([rule('image-alt', ['critical', 'serious', 'moderate', 'minor'])], [rule('region', n(2))]), ruleImpact);
    expect(s.wFail).toBe(18);
    expect(s.wTotal).toBe(20);
    expect(s.counts).toEqual({ critical: 1, serious: 1, moderate: 1, minor: 1 });
    expect(s.score).toBe(10);
  });

  it('has no score without applicable checks', () => {
    expect(scorePage(page([], []), ruleImpact).score).toBeNull();
    const onlyIncomplete = scorePage(page([], [], [rule('color-contrast', n(4, 'serious'))]), ruleImpact);
    expect(onlyIncomplete.score).toBeNull();
    expect(onlyIncomplete.incompleteNodes).toBe(4);
    expect(onlyIncomplete.wTotal).toBe(0);
  });

  it('rounds an exact half up', () => {
    // 1 minor failure, 39 minor passes: 100 × (1 − 1/40) = 97.5
    expect(scorePage(page([rule('region', n(1, 'minor'))], [rule('region', n(39))]), ruleImpact).score).toBe(98);
  });

  it('never shows 100 with a failure', () => {
    // 100 × (1 − 1/1001) = 99.9 rounds to 100 without the clamp
    const s = scorePage(page([rule('region', n(1, 'minor'))], [rule('image-alt', n(100))]), ruleImpact);
    expect(s.score).toBe(99);
    expect(scorePage(page([], [rule('image-alt', n(3))]), ruleImpact).score).toBe(100);
  });

  it('scores 0 when nothing passes', () => {
    expect(scorePage(page([rule('label', n(2, 'critical'))], []), ruleImpact).score).toBe(0);
  });

  it('falls back to the rule impact for a node without one', () => {
    const s = scorePage(page([rule('color-contrast', [null, 'minor'])], []), ruleImpact);
    expect(s.wFail).toBe(6);
    expect(s.counts.serious).toBe(1);
  });

  it('propagates the error for an unknown rule id', () => {
    expect(() => scorePage(page([], [rule('no-such-rule', n(1))]), ruleImpact)).toThrow(/unknown rule/);
    expect(() => scorePage(page([rule('no-such-rule', [null])], []), ruleImpact)).toThrow(/unknown rule/);
  });

  it('lists the top rules by weight, then nodes, then id', () => {
    const s = scorePage(
      page(
        [
          rule('region', n(5, 'minor'), 'minor'),
          rule('heading-order', n(1, 'moderate'), 'moderate'),
          rule('label', n(1, 'critical'), 'critical'),
          rule('image-alt', n(1, 'critical'), 'critical'),
          rule('color-contrast', n(2, 'serious'), 'serious'),
        ],
        [],
      ),
      ruleImpact,
    );
    expect(s.topRules.map((r) => r.id)).toEqual(['color-contrast', 'image-alt', 'label']);
    expect(s.topRules).toHaveLength(TRY.topRules);
    expect(s.topRules[0]).toEqual({ id: 'color-contrast', help: 'help color-contrast', helpUrl: 'https://x/color-contrast', impact: 'serious', nodes: 2, weight: 10 });
  });
});

describe('siteScore', () => {
  const withScore = (score: number | null): PageScore => ({ score, wFail: 0, wTotal: 0, counts: { critical: 0, serious: 0, moderate: 0, minor: 0 }, incompleteNodes: 0, topRules: [] });

  it('averages page scores, skipping pages without one', () => {
    expect(siteScore([withScore(100), withScore(null), withScore(51)])).toBe(76);
    expect(siteScore([withScore(90), withScore(80), withScore(71)])).toBe(80);
  });

  it('is null when no page has a score', () => {
    expect(siteScore([withScore(null), withScore(null)])).toBeNull();
    expect(siteScore([])).toBeNull();
  });
});

import { describe, expect, it } from 'vitest';
import { preloadLast, preloadPlan } from '../src/api/preload.js';
import type { EffectiveRule } from '../src/api/config.js';
import { BUILTIN_RULES } from '../src/api/meta.js';

// Only the fields preload reads; the entries themselves come from rules.json.
const rule = (id: string): EffectiveRule => {
  const builtin = BUILTIN_RULES.find((r) => r.id === id);
  if (builtin === undefined) throw new Error(id);
  return { id, builtin, enabled: true } as EffectiveRule;
};

describe('preload (options-run.md)', () => {
  const rules = [rule('no-autoplay-audio'), rule('blink'), rule('video-caption')];

  it('lists rules that need preloaded assets last', () => {
    expect(preloadLast(rules).map((r) => r.id)).toEqual(['blink', 'video-caption', 'no-autoplay-audio']);
  });

  it('plans the assets the rules need, by option form', () => {
    expect([...preloadPlan(undefined, rules).assets]).toEqual(['media']);
    expect(preloadPlan(true, rules).timeout).toBe(10000);
    expect([...preloadPlan(false, rules).assets]).toEqual([]);
    expect([...preloadPlan({ assets: ['cssom'] }, rules).assets]).toEqual([]);
    expect(preloadPlan({ assets: ['media'], timeout: 50 }, rules)).toEqual({ assets: new Set(['media']), timeout: 50 });
    expect([...preloadPlan({}, rules).assets]).toEqual(['media']);
    expect([...preloadPlan(undefined, [rule('blink')]).assets]).toEqual([]);
  });
});

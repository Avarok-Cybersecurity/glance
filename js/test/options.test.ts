import { describe, expect, it } from 'vitest';
import { Config, type EffectiveRule } from '../src/api/config.js';
import { fastMode, normalizeRunOptions, runCheckOverrides, selectRules } from '../src/api/options.js';
import { BUILTIN_RULES } from '../src/api/meta.js';

const ids = new Set(['image-alt', 'label', 'target-size']);

describe('runOnly normalisation (options-run.md)', () => {
  it.each([
    ['image-alt', { type: 'rule', values: ['image-alt'] }],
    ['wcag2aa', { type: 'tag', values: ['wcag2aa'] }],
    [['image-alt', 'label'], { type: 'rule', values: ['image-alt', 'label'] }],
    [['wcag2a', 'wcag2aa'], { type: 'tag', values: ['wcag2a', 'wcag2aa'] }],
    [{ type: 'rules', values: ['label'] }, { type: 'rule', values: ['label'] }],
    [{ type: 'tags', values: ['x'] }, { type: 'tag', values: ['x'] }],
    [['nope-rule'], { type: 'tag', values: ['nope-rule'] }],
  ])('%j', (runOnly, want) => {
    expect(normalizeRunOptions({ runOnly }, ids).runOnly).toEqual(want);
  });

  it.each([
    [['wcag2a', 'image-alt'], 'runOnly cannot be both rules and tags'],
    [{ type: 'foo', values: ['a'] }, "Unknown runOnly type 'foo'"],
    [[], 'runOnly.values must be a non-empty array'],
    [{ type: 'tag', values: [] }, 'runOnly.values must be a non-empty array'],
    [{ type: 'tag' }, 'runOnly.values must be a non-empty array'],
    [{ type: 'rule', values: ['nope-rule'] }, 'unknown rule `nope-rule` in options.runOnly'],
  ])('%j throws', (runOnly, message) => {
    expect(() => normalizeRunOptions({ runOnly }, ids)).toThrow(message);
  });

  it('ignores a runOnly that is not a string, array or object', () => {
    expect(normalizeRunOptions({ runOnly: 5 }, ids)).toEqual({ runOnly: 5 });
  });

  it('rejects unknown ids in rules', () => {
    expect(() => normalizeRunOptions({ rules: { nope: { enabled: true } } }, ids)).toThrow('unknown rule `nope` in options.rules');
  });
});

function rule(id: string, tags: string[], enabled: boolean): EffectiveRule {
  const builtin = BUILTIN_RULES[0] ?? null;
  return {
    id, builtin, custom: null, layer: 'core', tags, actIds: [], impact: 'serious', enabled, reviewOnFail: false,
    pageLevel: false, topWindowOnly: false, description: '', help: '', helpUrl: undefined, checks: [],
  };
}

describe('rule selection', () => {
  const registry = [
    rule('a', ['wcag2a'], true),
    rule('b', ['wcag2a', 'experimental'], false),
    rule('c', ['wcag2a', 'deprecated'], false),
    rule('d', ['wcag22aa'], false),
    rule('e', ['best-practice'], true),
  ];
  const pick = (o: Record<string, unknown>): string[] =>
    selectRules(normalizeRunOptions(o, new Set(registry.map((r) => r.id))), registry).map((r) => r.id);

  it('runs enabled rules by default, with rules overrides', () => {
    expect(pick({})).toEqual(['a', 'e']);
    expect(pick({ rules: { a: { enabled: false }, d: { enabled: true } } })).toEqual(['d', 'e']);
  });

  it('tag mode ignores enabled but excludes experimental and deprecated unless asked', () => {
    expect(pick({ runOnly: ['wcag2a'] })).toEqual(['a']);
    expect(pick({ runOnly: ['wcag2a', 'experimental'] })).toEqual(['a', 'b']);
    expect(pick({ runOnly: ['deprecated'] })).toEqual(['c']);
    expect(pick({ runOnly: ['wcag22aa'] })).toEqual(['d']);
    expect(pick({ runOnly: ['WCAG2A'] })).toEqual([]);
  });

  it('rule mode runs exactly the listed rules and ignores the rules option', () => {
    expect(pick({ runOnly: ['d'], rules: { e: { enabled: true }, d: { enabled: false } } })).toEqual(['d']);
  });
});

describe('the run option `checks` (differential cases aria-valid-attr/05, aria-valid-attr-value/09)', () => {
  it('reads enabled flags and replacement options, ignoring malformed entries', () => {
    const m = runCheckOverrides({ 'aria-valid-attr': { options: ['aria-foo'] }, 'has-alt': { enabled: false }, x: 3 });
    expect([...m.entries()]).toEqual([['aria-valid-attr', { options: ['aria-foo'] }], ['has-alt', { enabled: false }]]);
    expect(runCheckOverrides(undefined).size).toBe(0);
  });
  it('overrides rules.json and configure() for one run', () => {
    const config = new Config();
    config.checks.set('has-alt', { id: 'has-alt', options: 'configured' });
    expect(config.checkSettings('has-alt', undefined)).toEqual({ enabled: true, options: 'configured' });
    expect(config.checkSettings('has-alt', { options: null })).toEqual({ enabled: true, options: null });
    expect(config.checkSettings('aria-label', { enabled: false })).toEqual({ enabled: false, options: null });
  });
});

describe('the run option `fast` (options-run.md, glance extension)', () => {
  it('is exact mode when absent and reads a boolean as given', () => {
    expect(fastMode(normalizeRunOptions({}, ids))).toBe(false);
    expect(fastMode(normalizeRunOptions({ fast: false }, ids))).toBe(false);
    expect(fastMode(normalizeRunOptions({ fast: true }, ids))).toBe(true);
  });
  it.each([['yes'], [1], [null], [{}]])('throws before any work starts on %j', (fast) => {
    expect(() => normalizeRunOptions({ fast }, ids)).toThrow('options.fast must be a boolean');
    expect(() => fastMode({ fast })).toThrow('options.fast must be a boolean');
  });
});

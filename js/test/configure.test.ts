import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { createAxe } from '../src/api/index.js';

// The implemented rules, read from the SSOT (rules.json) so the test follows each new rule.
const IMPLEMENTED_RULES = (
  JSON.parse(readFileSync(new URL('../../rules.json', import.meta.url), 'utf8')) as {
    rules: { id: string; implemented: boolean; tags: string[] }[];
  }
).rules.filter((r) => r.implemented);
const IMPLEMENTED: string[] = IMPLEMENTED_RULES.map((r) => r.id);
const tagged = (tags: string[]): string[] =>
  IMPLEMENTED_RULES.filter((r) => r.tags.some((t) => tags.includes(t))).map((r) => r.id);

const make = () => createAxe({ win: null, engine: () => { throw new Error('unused'); }, log: () => undefined });
const helpUrl = (axe: ReturnType<typeof make>): unknown =>
  axe.getRules().find((r) => r.ruleId === 'blink')?.helpUrl;

describe('configure (api-configure.md)', () => {
  it('throws a TypeError without an argument and ignores non-objects', () => {
    const axe = make();
    expect(() => axe.configure(undefined)).toThrow(TypeError);
    expect(() => axe.configure('x')).not.toThrow();
    expect(() => axe.configure({ reporter: 'nope', branding: 5 })).not.toThrow();
  });

  it('builds helpUrl from branding, and reset restores it', () => {
    const axe = make();
    const base = 'https://dequeuniversity.com/rules';
    expect(helpUrl(axe)).toBe(`${base}/axe/4.14/blink?application=axeAPI`);
    axe.configure({ branding: 'myapp' });
    expect(helpUrl(axe)).toBe(`${base}/axe/4.14/blink?application=myapp`);
    axe.configure({ branding: { brand: 'acme', application: 'tool' } });
    axe.configure({ branding: { brand: 'onlybrand' } });
    expect(helpUrl(axe)).toBe(`${base}/onlybrand/4.14/blink?application=tool`);
    axe.reset();
    expect(helpUrl(axe)).toBe(`${base}/axe/4.14/blink?application=axeAPI`);
  });

  it('validates check and rule entries', () => {
    const axe = make();
    expect(() => axe.configure({ checks: [{ evaluate: 'x' }] })).toThrow(
      new TypeError('Configured check {"evaluate":"x"} is invalid. Checks must be an object with at least an id property'));
    expect(() => axe.configure({ rules: [{ selector: 'p' }] })).toThrow(
      new TypeError('Configured rule {"selector":"p"} is invalid. Rules must be an object with at least an id property'));
  });

  it('fails fast on what glance cannot honour yet', () => {
    const axe = make();
    expect(() => axe.configure({ standards: {} })).toThrow('glance does not support standards overrides yet');
    expect(() => axe.configure({ rules: [{ id: 'blink', selector: 'p' }] })).toThrow(/overriding `selector` of built-in rule `blink`/);
    expect(() => axe.configure({ checks: [{ id: 'c', evaluate: 'has-alt' }] })).toThrow(ReferenceError);
    expect(() => axe.configure({ locale: { rules: { 'no-such-rule': { help: 'x' } } } })).toThrow();
  });

  it.each([['4.0.0', null], ['4.14.0', null], ['4.14.1', null],
    ['4.14.2', 'Configured version 4.14.2 is not compatible with current axe version 4.14.1'],
    ['5.0.0', 'Configured version 5.0.0 is not compatible with current axe version 4.14.1'],
    ['4.14.1-canary.1', 'Configured version 4.14.1-canary.1 is not compatible with current axe version 4.14.1'],
    ['banana', 'Invalid configured version banana']])('axeVersion %s', (v, err) => {
    const axe = make();
    if (err === null) expect(() => axe.configure({ axeVersion: v })).not.toThrow();
    else expect(() => axe.configure({ axeVersion: v })).toThrow(err);
    if (err !== null) expect(() => axe.configure({ ver: v })).toThrow(err);
  });

  it('validates allowedOrigins', () => {
    const axe = make();
    expect(() => axe.configure({ allowedOrigins: 'x' })).toThrow(new TypeError('Allowed origins property must be an array'));
    expect(() => axe.configure({ allowedOrigins: ['*'] })).toThrow('"*" is not allowed. Use "<unsafe_all_origins>" instead');
  });

  it('overrides rule fields and disables the others', () => {
    const axe = make();
    axe.configure({ rules: [{ id: 'blink', tags: ['x-tag'], enabled: true }], disableOtherRules: true });
    expect(axe.getRules(['x-tag']).map((r) => r.ruleId)).toEqual(['blink']);
    expect(axe.getRules().filter((r) => r.enabled).map((r) => r.ruleId)).toEqual(['blink']);
  });
});

describe('getRules and reporters (api-reporters.md)', () => {
  it('lists only implemented rules, keys in order, OR tag filter, exact case', () => {
    const axe = make();
    const all = axe.getRules();
    expect(all.map((r) => r.ruleId)).toEqual(IMPLEMENTED);
    expect(IMPLEMENTED).toEqual(expect.arrayContaining(['blink', 'button-name', 'document-title', 'frame-tested', 'html-has-lang', 'image-alt']));
    const byId = (id: string) => all.find((r) => r.ruleId === id) ?? {};
    expect(Object.keys(byId('button-name'))).toEqual(['ruleId', 'description', 'help', 'helpUrl', 'tags', 'actIds', 'enabled']);
    expect(Object.keys(byId('blink'))).not.toContain('actIds');
    expect(axe.getRules(['wcag242', 'wcag222']).map((r) => r.ruleId)).toEqual(tagged(['wcag242', 'wcag222']));
    expect(tagged(['wcag242', 'wcag222'])).toEqual(expect.arrayContaining(['blink', 'document-title']));
    expect(axe.getRules(['WCAG2A'])).toEqual([]);
    expect(axe.getRules([])).toHaveLength(IMPLEMENTED.length);
  });

  it('lists custom rules after the built-ins and applies locale help', () => {
    const axe = make();
    axe.configure({ checks: [{ id: 'my-check', evaluate: () => true }], rules: [{ id: 'my-rule', selector: 'p', any: ['my-check'], tags: ['custom'], metadata: { help: 'Mine' } }] });
    expect(axe.getRules().map((r) => r.ruleId).at(-1)).toBe('my-rule');
    expect(axe.getRules(['custom'])[0]?.help).toBe('Mine');
    axe.configure({ locale: { rules: { blink: { help: 'Pas de blink' } } } });
    expect(axe.getRules().find((r) => r.ruleId === 'blink')?.help).toBe('Pas de blink');
    axe.resetLocale();
    expect(axe.getRules().find((r) => r.ruleId === 'blink')?.help).not.toBe('Pas de blink');
    axe.reset();
    expect(axe.getRules().map((r) => r.ruleId)).not.toContain('my-rule');
  });

  it('registers the five built-in reporters and falls back for unknown names', () => {
    const axe = make();
    for (const n of ['v1', 'v2', 'raw', 'rawEnv', 'no-passes']) expect(axe.hasReporter(n)).toBe(true);
    expect(axe.hasReporter('raw-env')).toBe(false);
    expect(typeof axe.getReporter('nope')).toBe('function');
    expect(axe.version).toBe('4.14.1');
  });
});

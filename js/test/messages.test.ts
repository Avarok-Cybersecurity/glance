import { describe, expect, it } from 'vitest';
import { failureSummary, render } from '../src/api/messages.js';
import { RULES_FILE } from '../src/api/meta.js';

describe('message templates (results-semantics.md)', () => {
  it('substitutes data and data properties', () => {
    expect(render('v=${data}', 3)).toBe('v=3');
    expect(render('v=${data.x}', { x: 'y' })).toBe('v=y');
    expect(render('${data.values}', { values: ['a', 'b'] })).toBe('a, b');
  });

  it('chooses by messageKey, falling back to default', () => {
    const t = { default: 'D', noLang: 'N' };
    expect(render(t, { messageKey: 'noLang' })).toBe('N');
    expect(render(t, { messageKey: 'other' })).toBe('D');
    expect(render(t, null)).toBe('D');
  });

  it('chooses singular or plural by array length', () => {
    const t = { singular: 'one ${data}', plural: 'many ${data}' };
    expect(render(t, ['a'])).toBe('one a');
    expect(render(t, ['a', 'b'])).toBe('many a, b');
  });

  it('builds failureSummary: none and all first, then any, indented', () => {
    const m = (message: string) => ({ message });
    const { all, any } = RULES_FILE.failureSummaries;
    expect(failureSummary(RULES_FILE.failureSummaries, [m('a1')], [m('l1')], [m('n1'), m('n2')])).toBe(`${all}\n  n1\n  n2\n  l1\n\n${any}\n  a1`);
    expect(failureSummary(RULES_FILE.failureSummaries, [m('a1')], [], [])).toBe(`${any}\n  a1`);
  });
});

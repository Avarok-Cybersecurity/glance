import { describe, expect, it } from 'vitest';
import { agreementPage, compatSection, disclaimer, tradesTable } from './compat-fast.mjs';

const same = { modes: ['rule'], runs: 4, rules: { 'image-alt': { runs: 4, identical: 4, sameNodes: 4 }, label: { runs: 2, identical: 2, sameNodes: 2 } } };
const trade = { id: 'skip-x', rules: ['label'], gives: 'misses x' };

describe('disclaimer', () => {
  it('says what fast mode may do and that it makes no trades', () => {
    const text = disclaimer([], 'COMPAT');
    expect(text).toContain('may miss findings or report them as incomplete');
    expect(text).toContain('never\nreports a violation that exact mode would not.');
    expect(text).toContain('It currently makes no trades');
  });
  it('counts the trades and points at their list once there are some', () => {
    const text = disclaimer([trade], '[COMPAT.md](COMPAT.md#fast-mode)');
    expect(text).toContain('It currently makes 1 trade, listed in [COMPAT.md](COMPAT.md#fast-mode).');
    expect(text).not.toContain('no trades');
  });
});

describe('the COMPAT section', () => {
  it('lists no trades and one summary line while every rule agrees', () => {
    const s = compatSection([], same);
    expect(s).toContain('Trades: none.');
    expect(s).toContain('identical for every rule on every run: 2 rules, 4 runs.');
    expect(s).not.toContain('| Rule |');
  });
  it('tables the trades and the rules that differ, with their rates', () => {
    const differ = { ...same, rules: { ...same.rules, label: { runs: 3, identical: 1, sameNodes: 2 } } };
    const s = compatSection([trade], differ);
    expect(tradesTable([trade])).toContain('| `skip-x` | `label` | misses x |');
    expect(s).toContain('| `label` | 3 | 33.3% | 66.6% |');
    expect(s).not.toContain('| `image-alt` |');
  });
});

describe('the agreement page', () => {
  it('has a row per rule', () => {
    const page = agreementPage(same, 'generated');
    expect(page).toContain('| `image-alt` | 4 | 100% | 100% |');
    expect(page).toContain('| `label` | 2 | 100% | 100% |');
    expect(page.endsWith('\n')).toBe(true);
  });
});

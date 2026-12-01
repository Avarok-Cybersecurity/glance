import { describe, expect, it } from 'vitest';
import { compatSection, disclaimer, tradesTable } from './compat-fast.mjs';

const trade = { id: 'skip-x', rules: ['label', 'image-alt'], gives: 'misses x' };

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
  it('says there are no trades while the list is empty', () => {
    const s = compatSection([]);
    expect(s).toContain('Trades: none.');
    expect(s).not.toContain('| Trade |');
  });
  it('tables each trade with its rules and what it gives up', () => {
    expect(tradesTable([trade])).toContain('| `skip-x` | `label`, `image-alt` | misses x |');
    expect(compatSection([trade])).toContain('It currently makes 1 trade, listed in the table below.');
  });
});

import { describe, expect, it } from 'vitest';
import { COMPAT_BEGIN, COMPAT_END, compatSection, withCompat } from './report.mjs';

const source = { commit: '0123456789abcdef0123456789abcdef01234567' };

describe('compat section', () => {
  it('lists each departure with its consistency', () => {
    const s = compatSection([{ actId: 'abc123', name: 'X', key: 'failed-2', expected: 'failed', reference: 'passed', consistent: false }], source, 'linux');
    expect(s).toContain('`0123456789ab`');
    expect(s).toContain('| abc123 X | failed-2 | failed | passed | no |');
  });
  it('says None when the reference agrees everywhere', () => {
    expect(compatSection([], source, 'linux').endsWith('None.')).toBe(true);
  });
  it('replaces only the text between the markers', () => {
    const doc = `a\n${COMPAT_BEGIN}\nold\n${COMPAT_END}\nb\n`;
    expect(withCompat(doc, 'new')).toBe(`a\n${COMPAT_BEGIN}\nnew\n${COMPAT_END}\nb\n`);
  });
  it('fails fast when the markers are missing', () => {
    expect(() => withCompat('nothing', 'x')).toThrow(/act markers missing/);
  });
});

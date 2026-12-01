import { describe, expect, it } from 'vitest';
import { CANONICAL_PLATFORM, compatDecision, platformLine, recordedPlatform, unifiedDiff } from './compat.mjs';
import { COMPAT_BEGIN, COMPAT_END, compatSection, withCompat } from './report.mjs';

const source = { commit: '0123456789abcdef0123456789abcdef01234567' };
const row = (key, reference) => ({ actId: 'abc123', name: 'X', key, expected: 'failed', reference, consistent: false });
const doc = (rows, platform) => withCompat(`# t\n${COMPAT_BEGIN}\n${COMPAT_END}\n`, compatSection(rows, source, platform));

describe('platform record', () => {
  it('is written into the section header and read back', () => {
    expect(doc([], 'linux')).toContain(platformLine('linux'));
    expect(recordedPlatform(doc([], 'darwin'))).toBe('darwin');
    expect(recordedPlatform('no header')).toBeUndefined();
  });
});

describe('unifiedDiff', () => {
  it('shows the moved row with context, and nothing for equal texts', () => {
    const a = ['1', '2', '3', '4', '5'].join('\n');
    const b = ['1', '2', 'three', '4', '5'].join('\n');
    expect(unifiedDiff(a, b, 'expected', 'actual')).toEqual(['--- expected', '+++ actual', '@@ -1,5 +1,5 @@', ' 1', ' 2', '-3', '+three', ' 4', ' 5']);
    expect(unifiedDiff(a, a, 'x', 'y')).toEqual([]);
  });
  it('handles added and removed lines', () => {
    expect(unifiedDiff('a\nb', 'a\nb\nc', 'x', 'y')).toEqual(['--- x', '+++ y', '@@ -1,2 +1,3 @@', ' a', ' b', '+c']);
    expect(unifiedDiff('a\nb\nc', 'a\nc', 'x', 'y')).toEqual(['--- x', '+++ y', '@@ -1,3 +1,2 @@', ' a', '-b', ' c']);
  });
});

describe('compatDecision', () => {
  const committed = doc([row('failed-1', 'passed')], CANONICAL_PLATFORM);
  const same = { text: committed, rows: [row('failed-1', 'passed')], source, write: false, force: false };

  it('passes on the canonical platform when the section is fresh', () => {
    expect(compatDecision({ ...same, platform: CANONICAL_PLATFORM })).toMatchObject({ action: 'fresh' });
  });

  it('negative control: one edited row on the canonical platform is stale, with a diff naming it', () => {
    const d = compatDecision({ ...same, rows: [row('failed-1', 'cantTell')], platform: CANONICAL_PLATFORM });
    expect(d.action).toBe('stale');
    expect(d.diff).toContain('-| abc123 X | failed-1 | failed | passed | no |');
    expect(d.diff).toContain('+| abc123 X | failed-1 | failed | cantTell | no |');
    expect(d.next).toContain('cantTell');
  });

  it('skips the check, with a notice, on another platform', () => {
    const d = compatDecision({ ...same, rows: [row('failed-1', 'cantTell')], platform: 'darwin' });
    expect(d.action).toBe('skip');
    expect(d.notice).toMatch(/recorded on linux.*this is darwin/);
  });

  it('on the canonical platform, a section recorded elsewhere is stale', () => {
    const d = compatDecision({ ...same, text: doc([row('failed-1', 'passed')], 'darwin'), platform: CANONICAL_PLATFORM });
    expect(d.action).toBe('stale');
    expect(d.diff.some((l) => l.startsWith('+') && l.includes('`linux`'))).toBe(true);
  });

  it('writes on the canonical platform, refuses elsewhere unless forced', () => {
    expect(compatDecision({ ...same, write: true, platform: CANONICAL_PLATFORM }).action).toBe('write');
    const refused = compatDecision({ ...same, write: true, platform: 'darwin' });
    expect(refused.action).toBe('refuse');
    const forced = compatDecision({ ...same, write: true, force: true, platform: 'darwin' });
    expect(forced.action).toBe('write');
    expect(recordedPlatform(forced.next)).toBe('darwin');
  });
});

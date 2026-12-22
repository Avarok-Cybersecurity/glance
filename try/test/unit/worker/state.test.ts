// The Durable Objects' decisions (budget and crawl admission) and the HMAC tokens.
import { describe, expect, it } from 'vitest';
import { TRY } from '../../../src/core/config.js';
import { begin, emptyBudget, end } from '../../../src/worker/budget-logic.js';
import { admit, type CrawlState } from '../../../src/worker/ledger-logic.js';
import { hmacTokens } from '../../../src/worker/token.js';

const T0 = Date.UTC(2026, 11, 22, 12);
const LIMIT = 100;

describe('browser budget', () => {
  it('refuses new sessions once the month is used up', () => {
    let s = emptyBudget(T0);
    s = begin(s, T0, LIMIT, 'a').state;
    s = end(s, T0 + 1000, LIMIT, 'a', 99.2).state;
    expect(s.used).toBe(100);
    expect(begin(s, T0 + 2000, LIMIT, 'b').result).toEqual({ ok: false, reason: 'budget' });
  });

  it('caps the browsers open at once, site-wide', () => {
    let s = emptyBudget(T0);
    for (let i = 0; i < TRY.budget.maxConcurrentBrowsers; i++) {
      const r = begin(s, T0, LIMIT, `l${i}`);
      expect(r.result.ok).toBe(true);
      s = r.state;
    }
    expect(begin(s, T0, LIMIT, 'one-more').result).toEqual({ ok: false, reason: 'busy' });
  });

  it('charges a lease never released its whole lease time, once', () => {
    const roomy = TRY.budget.leaseSeconds * 10;
    let s = begin(emptyBudget(T0), T0, roomy, 'lost').state;
    s = begin(s, T0 + TRY.budget.leaseSeconds * 1000, roomy, 'next').state;
    expect(s.used).toBe(TRY.budget.leaseSeconds);
    expect(Object.keys(s.leases)).toEqual(['next']);
    expect(end(s, T0 + TRY.budget.leaseSeconds * 1000 + 1, roomy, 'lost', 5).state.used).toBe(TRY.budget.leaseSeconds);
  });

  it('starts each calendar month from zero', () => {
    const s = { ...emptyBudget(T0), used: LIMIT };
    const next = begin(s, Date.UTC(2027, 0, 1), LIMIT, 'jan');
    expect(next.result.ok).toBe(true);
    expect(next.state.month).toBe('2027-01');
  });

  it('alerts each threshold once per month, as it is crossed', () => {
    let s = begin(emptyBudget(T0), T0, LIMIT, 'a').state;
    const first = end(s, T0, LIMIT, 'a', 55);
    expect(first.alerts.map((a) => a.fraction)).toEqual([0.5]);
    s = begin(first.state, T0, LIMIT, 'b').state;
    const second = end(s, T0, LIMIT, 'b', 50);
    expect(second.alerts.map((a) => a.fraction)).toEqual([0.8, 1]);
    s = begin(second.state, T0, LIMIT * 10, 'c').state;
    expect(end(s, T0, LIMIT * 10, 'c', 1).alerts).toEqual([]);
  });
});

describe('crawl admission', () => {
  const state: CrawlState = { origin: 'https://site.example', cap: 2, taken: 0, expires: 1000, robots: { allow: [], disallow: ['/private/'] } };

  it('counts pages up to the cap and no further', () => {
    const a = admit(state, new URL('https://site.example/'), 10);
    const b = admit(a.state, new URL('https://site.example/b'), 10);
    const c = admit(b.state, new URL('https://site.example/c'), 10);
    expect([a.admission.ok, b.admission.ok, c.admission]).toEqual([true, true, expect.objectContaining({ ok: false, error: 'cap' })]);
  });

  it('refuses another origin, a disallowed path and an expired crawl, without counting them', () => {
    expect(admit(state, new URL('https://other.example/'), 10)).toMatchObject({ state, admission: { ok: false, error: 'off-origin' } });
    expect(admit(state, new URL('http://site.example/'), 10).admission).toMatchObject({ error: 'off-origin' });
    expect(admit(state, new URL('https://site.example/private/x'), 10)).toMatchObject({ state, admission: { ok: false, error: 'robots' } });
    expect(admit(state, new URL('https://site.example/'), 1000).admission).toMatchObject({ error: 'expired' });
  });
});

describe('tokens', () => {
  const key = new Uint8Array(32).fill(7);

  it('verifies what it signed, and nothing else', async () => {
    const t = await hmacTokens(key);
    const token = await t.sign('scan', 'abc', 2000, []);
    expect(await t.verify('scan', 'abc', token, 1999, [])).toBe(true);
    expect(await t.verify('scan', 'abc', token, 2000, [])).toBe(false);
    expect(await t.verify('crawl', 'abc', token, 1, [])).toBe(false);
    expect(await t.verify('scan', 'abd', token, 1, [])).toBe(false);
    expect(await t.verify('scan', 'abc', token.replace(/^2000/, '9999'), 1, [])).toBe(false);
    expect(await t.verify('scan', 'abc', token.replace(/\.(.)/, (_, c: string) => `.${c === 'A' ? 'B' : 'A'}`), 1, [])).toBe(false);
    // The last character carries two spare bits: a second spelling of the same MAC is refused too.
    const last = token.at(-1) ?? '';
    const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
    const twin = alphabet[(alphabet.indexOf(last) & ~3) | ((alphabet.indexOf(last) + 1) & 3)] ?? '';
    expect(await t.verify('scan', 'abc', `${token.slice(0, -1)}${twin}`, 1, [])).toBe(false);
    expect(await (await hmacTokens(new Uint8Array(32).fill(8))).verify('scan', 'abc', token, 1, [])).toBe(false);
  });

  it('binds its fields', async () => {
    const t = await hmacTokens(key);
    const token = await t.sign('crawl', 'id', 50, ['https://a.example', '5']);
    expect(await t.verify('crawl', 'id', token, 1, ['https://a.example', '5'])).toBe(true);
    expect(await t.verify('crawl', 'id', token, 1, ['https://a.example', '50'])).toBe(false);
  });
});

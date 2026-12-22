// The free limit: when the monthly budget's period ends, the refusal the page recognises, and
// which cloud-browser start-up failures count as a quota.
import { describe, expect, it } from 'vitest';
import { FREE_LIMIT } from '../../../src/core/types.js';
import { begin, emptyBudget, end, periodEnd, withinBudget } from '../../../src/worker/budget-logic.js';
import { freeLimit, isQuotaRefusal } from '../../../src/worker/limit.js';

describe('the budget period', () => {
  it('ends at the first instant of the next calendar month, UTC', () => {
    expect(new Date(periodEnd(Date.UTC(2026, 11, 22, 15, 30))).toISOString()).toBe('2027-01-01T00:00:00.000Z');
    expect(new Date(periodEnd(Date.UTC(2027, 0, 31, 23, 59, 59))).toISOString()).toBe('2027-02-01T00:00:00.000Z');
    expect(new Date(periodEnd(Date.UTC(2027, 1, 1))).toISOString()).toBe('2027-03-01T00:00:00.000Z');
  });

  it('is within budget until the seconds used reach the limit, and again in the next period', () => {
    const t = Date.UTC(2026, 11, 22);
    let s = begin(emptyBudget(t), t, 10, 'a').state;
    expect(withinBudget(s, t, 10)).toBe(true);
    s = end(s, t, 10, 'a', 10).state;
    expect(withinBudget(s, t, 10)).toBe(false);
    expect(withinBudget(s, periodEnd(t), 10)).toBe(true);
  });
});

describe('the free-limit refusal', () => {
  it('names the reset day and is recognisable by its code', async () => {
    const now = Date.UTC(2026, 11, 22, 12);
    const res = freeLimit(periodEnd(now), now);
    expect(res.status).toBe(503);
    expect(res.headers.get('Retry-After')).toBe(String((periodEnd(now) - now) / 1000));
    const body = (await res.json()) as { error: string; message: string };
    expect(body.error).toBe(FREE_LIMIT);
    expect(body.message).toMatch(/free limit for this month is reached/);
    expect(body.message).toMatch(/resets on 1 January 2027 at 00:00 UTC/);
  });

  it("says try again later when the cloud browser's own quota is the cause", async () => {
    const body = (await freeLimit(null, 0).json()) as { error: string; message: string };
    expect(body.error).toBe(FREE_LIMIT);
    expect(body.message).toMatch(/try again later/);
  });
});

describe('cloud-browser start-up failures', () => {
  it('counts a 429 or a limit as a quota, and anything else as a fault', () => {
    for (const m of ['Unable to create new browser: code: 429: message: Too Many Requests', 'Browser time limit exceeded for today', 'rate limit reached']) {
      expect(isQuotaRefusal(m)).toBe(true);
    }
    for (const m of ['WebSocket closed unexpectedly', 'net::ERR_NAME_NOT_RESOLVED', 'Protocol error (Target.createTarget)']) {
      expect(isQuotaRefusal(m)).toBe(false);
    }
  });
});

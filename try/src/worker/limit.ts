// The free limit, as the visitor meets it. Two sources: the monthly browser budget (budget-logic.ts),
// which resets at the start of the next calendar month (UTC), and the cloud browser refusing a new
// session for its own quota, whose reset this Worker does not know.
import { FREE_LIMIT } from '../core/types.js';
import { refuse } from './http.js';

/** The cloud browser would not start a session because a quota or rate limit was reached. */
export class BrowserQuota extends Error {
  constructor(cause: string) {
    super(`the cloud browser refused a new session: ${cause}`);
    this.name = 'BrowserQuota';
  }
}

/** Whether a failure to start a cloud browser is a quota or rate limit (HTTP 429), not a fault. */
export function isQuotaRefusal(message: string): boolean {
  return /\b429\b|too many requests|rate limit|limit exceeded|time limit|quota/i.test(message);
}

const DAY = new Intl.DateTimeFormat('en-GB', { timeZone: 'UTC', day: 'numeric', month: 'long', year: 'numeric' });

/** The refusal for a reached free limit; `resetsMs` is when the budget resets, or null if unknown. */
export function freeLimit(resetsMs: number | null, nowMs: number): Response {
  if (resetsMs === null) {
    return refuse(503, FREE_LIMIT, "The cloud browser's free limit is reached for now, so no new pages can be scanned. Please try again later.", 3600);
  }
  const message = `Try now's free limit for this month is reached, so no new pages can be scanned for now. It resets on ${DAY.format(resetsMs)} at 00:00 UTC.`;
  return refuse(503, FREE_LIMIT, message, Math.max(1, Math.ceil((resetsMs - nowMs) / 1000)));
}

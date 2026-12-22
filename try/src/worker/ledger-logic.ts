// A crawl's admission rule, pure: ledger.ts holds the state in one Durable Object per crawl.
import { isAllowed, type RobotsRules } from '../core/robots.js';

export interface CrawlState {
  origin: string;
  cap: number;
  taken: number;
  /** Unix seconds. */
  expires: number;
  robots: RobotsRules;
}

export type Admission = { ok: true } | { ok: false; error: 'expired' | 'off-origin' | 'robots' | 'cap'; message: string };

/** Pure: may this crawl render `url` now? Counts the page when it may. */
export function admit(state: CrawlState, url: URL, nowSeconds: number): { state: CrawlState; admission: Admission } {
  const no = (error: Exclude<Admission, { ok: true }>['error'], message: string) => ({ state, admission: { ok: false, error, message } as Admission });
  if (nowSeconds >= state.expires) return no('expired', 'This crawl has expired. Start a new one.');
  if (url.origin !== state.origin) return no('off-origin', 'A crawl stays on the site it started on.');
  if (!isAllowed(state.robots, `${url.pathname}${url.search}`)) return no('robots', "The site's robots.txt asks crawlers not to visit this page.");
  if (state.taken >= state.cap) return no('cap', `This crawl has reached its limit of ${state.cap} pages.`);
  return { state: { ...state, taken: state.taken + 1 }, admission: { ok: true } };
}

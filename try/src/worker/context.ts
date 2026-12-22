// What the routes need, as interfaces (SBIO): the routes never read `env` or call global I/O.
// index.ts builds a Ctx from the bindings once per request.
import type { BeginResult } from './budget-logic.js';
import type { Renderer } from './browser.js';
import type { Settings, TurnstileKeys, Parsed } from './env.js';
import type { FetchDeps } from './fetcher.js';
import type { Admission, CrawlState } from './ledger.js';
import type { Store } from './snapshot.js';
import type { Tokens } from './token.js';

export interface BudgetPort {
  begin(leaseId: string, limitSeconds: number): Promise<BeginResult>;
  withinBudget(limitSeconds: number): Promise<boolean>;
  end(leaseId: string, seconds: number, limitSeconds: number): Promise<void>;
}

export interface CrawlPort {
  init(state: CrawlState): Promise<void>;
  admit(url: string, nowSeconds: number): Promise<Admission>;
}

export interface Ctx {
  origin: string;
  settings: Settings;
  tokens: Tokens;
  turnstile: Parsed<TurnstileKeys>;
  renderer: Renderer;
  /** Fresh per render: the resolver caches DNS answers for one render only. */
  fetchDeps(): FetchDeps;
  /** The Worker's fetch, for calls that are not to the scanned site (Turnstile's siteverify). */
  fetch: typeof fetch;
  store: Store;
  budget: BudgetPort;
  crawls(id: string): CrawlPort;
  limits: { scan: RateLimit; crawl: RateLimit };
  nowMs(): number;
}

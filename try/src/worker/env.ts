// The Worker's bindings (wrangler.jsonc) and the settings parsed from them. Vars are required:
// a missing or malformed one fails the request closed with a message, never a fallback value.
// Secrets are optional by design: without TOKEN_KEY nothing is scanned; without both Turnstile
// keys the crawl is refused (the single-page scan still works).
import type { BrowserBudget } from './budget.js';
import type { CrawlLedger } from './ledger.js';
import type { SnapshotStore } from './snapshot-store.js';

export interface Env {
  BROWSER: Fetcher;
  BUDGET: DurableObjectNamespace<BrowserBudget>;
  CRAWLS: DurableObjectNamespace<CrawlLedger>;
  SNAPSHOTS: DurableObjectNamespace<SnapshotStore>;
  SCAN_LIMIT: RateLimit;
  CRAWL_LIMIT: RateLimit;
  /** Browser seconds Try now may use per calendar month (UTC) before it answers "busy". */
  BROWSER_SECONDS_MONTHLY_LIMIT: string;
  /** The hostname Turnstile's siteverify must report for a token to count. */
  TURNSTILE_HOSTNAME: string;
  /** Secrets, set by CI (.github/workflows/site.yml). */
  TOKEN_KEY?: string;
  TURNSTILE_SITE_KEY?: string;
  TURNSTILE_SECRET_KEY?: string;
}

export interface Settings {
  monthlySeconds: number;
  turnstileHostname: string;
}

export type Parsed<T> = { ok: true; value: T } | { ok: false; problem: string };

export function parseSettings(env: Env): Parsed<Settings> {
  const monthly = Number(env.BROWSER_SECONDS_MONTHLY_LIMIT);
  if (!Number.isInteger(monthly) || monthly <= 0) return { ok: false, problem: 'BROWSER_SECONDS_MONTHLY_LIMIT must be a positive integer' };
  const host = env.TURNSTILE_HOSTNAME;
  if (typeof host !== 'string' || !/^[a-z0-9.-]+$/.test(host)) return { ok: false, problem: 'TURNSTILE_HOSTNAME must be a hostname' };
  return { ok: true, value: { monthlySeconds: monthly, turnstileHostname: host } };
}

/** The token key: at least 32 bytes, given as hex (CI generates it with `openssl rand -hex 32`). */
export function parseTokenKey(env: Env): Parsed<Uint8Array<ArrayBuffer>> {
  const hex = env.TOKEN_KEY;
  if (hex === undefined || hex === '') return { ok: false, problem: 'TOKEN_KEY is not set' };
  if (!/^(?:[0-9a-f]{2}){32,}$/i.test(hex)) return { ok: false, problem: 'TOKEN_KEY must be at least 32 bytes of hex' };
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return { ok: true, value: out };
}

export interface TurnstileKeys {
  siteKey: string;
  secretKey: string;
}

/** Both keys or neither: one without the other is a configuration fault, reported as such. */
export function parseTurnstile(env: Env): Parsed<TurnstileKeys> {
  const site = env.TURNSTILE_SITE_KEY ?? '';
  const secret = env.TURNSTILE_SECRET_KEY ?? '';
  if (site === '' && secret === '') return { ok: false, problem: 'Turnstile is not configured' };
  if (site === '' || secret === '') return { ok: false, problem: 'only one of the two Turnstile keys is set' };
  return { ok: true, value: { siteKey: site, secretKey: secret } };
}

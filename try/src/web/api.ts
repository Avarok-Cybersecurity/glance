// Calls to this site's Worker (/try/api/*). A refusal arrives as { error, message }; it becomes an
// ApiFailure whose message is the Worker's sentence for the visitor.
import type { ApiError, CrawlResponse, RenderResponse, TryConfigResponse } from '../core/types.js';

export class ApiFailure extends Error {
  constructor(readonly code: string, message: string, readonly status: number) {
    super(message);
  }
}

const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);

function isApiError(v: unknown): v is ApiError {
  return isObject(v) && typeof v.error === 'string' && typeof v.message === 'string';
}

async function call(path: string, init: RequestInit): Promise<unknown> {
  const res = await fetch(path, { ...init, credentials: 'omit', cache: 'no-store' });
  const body: unknown = await res.json().catch(() => undefined);
  if (!res.ok) {
    if (isApiError(body)) throw new ApiFailure(body.error, body.message, res.status);
    throw new ApiFailure('http', `The Try now service answered HTTP ${res.status}.`, res.status);
  }
  return body;
}

function expect<T>(body: unknown, guard: (v: unknown) => v is T, what: string): T {
  if (!guard(body)) throw new ApiFailure('shape', `The Try now service sent an unexpected ${what}.`, 200);
  return body;
}

const post = (path: string, body: unknown, signal: AbortSignal): Promise<unknown> =>
  call(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal });

const isStrings = (v: unknown): v is string[] => Array.isArray(v) && v.every((x) => typeof x === 'string');

function isRender(v: unknown): v is RenderResponse {
  return isObject(v) && typeof v.url === 'string' && typeof v.requested === 'string' && typeof v.title === 'string'
    && isStrings(v.links) && typeof v.frame === 'string' && typeof v.thumbnail === 'string' && typeof v.expires === 'number';
}

function isCrawl(v: unknown): v is CrawlResponse {
  return isObject(v) && isObject(v.ticket) && typeof v.ticket.id === 'string' && typeof v.ticket.token === 'string'
    && typeof v.origin === 'string' && typeof v.pages === 'number' && typeof v.robots === 'string'
    && isObject(v.rules) && isStrings(v.rules.allow) && isStrings(v.rules.disallow);
}

function isConfig(v: unknown): v is TryConfigResponse {
  return isObject(v) && isObject(v.crawl) && typeof v.crawl.available === 'boolean';
}

export const api = {
  config: async (signal: AbortSignal) => expect(await call('/try/api/config', { signal }), isConfig, 'configuration'),
  render: async (url: string, crawl: CrawlResponse['ticket'] | null, signal: AbortSignal) =>
    expect(await post('/try/api/render', { url, crawl }, signal), isRender, 'scan result'),
  crawl: async (url: string, pages: number, turnstile: string, signal: AbortSignal) =>
    expect(await post('/try/api/crawl', { url, pages, turnstile }, signal), isCrawl, 'crawl'),
};

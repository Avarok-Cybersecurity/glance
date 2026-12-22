// A Resolver (src/core/guard.ts) over DNS over HTTPS, JSON API: A and AAAA asked separately,
// every address of both answers returned, so the guard can refuse a host if any of them is not
// public. The fetch function is injected (the Worker's global fetch in production).
import { TRY } from '../core/config.js';
import type { Resolver } from '../core/guard.js';
import { isRecord } from './http.js';

const TYPES = { A: 1, AAAA: 28 } as const;
const NXDOMAIN = 3;

async function ask(fetchFn: typeof fetch, host: string, type: keyof typeof TYPES): Promise<{ status: number; addresses: string[] }> {
  const url = `${TRY.endpoints.doh}?name=${encodeURIComponent(host)}&type=${type}`;
  const res = await fetchFn(url, { headers: { Accept: 'application/dns-json' }, signal: AbortSignal.timeout(TRY.fetch.timeoutMs) });
  if (!res.ok) throw new Error(`DNS lookup answered HTTP ${res.status}`);
  const body: unknown = await res.json();
  if (!isRecord(body) || typeof body.Status !== 'number') throw new Error('DNS lookup gave no status');
  const answers = Array.isArray(body.Answer) ? body.Answer : [];
  const addresses: string[] = [];
  for (const a of answers) {
    if (isRecord(a) && a.type === TYPES[type] && typeof a.data === 'string') addresses.push(a.data);
  }
  return { status: body.Status, addresses };
}

export function dohResolver(fetchFn: typeof fetch): Resolver {
  return {
    async resolve(host) {
      const [a, aaaa] = await Promise.all([ask(fetchFn, host, 'A'), ask(fetchFn, host, 'AAAA')]);
      if (a.status === NXDOMAIN && aaaa.status === NXDOMAIN) throw new Error('no such host');
      if (a.status !== 0 && aaaa.status !== 0) throw new Error(`DNS lookup failed (status ${a.status})`);
      return [...a.addresses, ...aaaa.addresses];
    },
  };
}

/** One lookup per host for the life of the wrapper (one render), so a page's many requests to its
 *  own host cost one DNS round trip. Failures are not cached. */
export function cachingResolver(inner: Resolver): Resolver {
  const seen = new Map<string, Promise<readonly string[]>>();
  return {
    resolve(host) {
      let p = seen.get(host);
      if (p === undefined) {
        p = inner.resolve(host);
        seen.set(host, p);
        p.catch(() => seen.delete(host));
      }
      return p;
    },
  };
}

// The guarded fetcher with a fake network: a plain function standing in for fetch (the one I/O
// it injects) and a table resolver. No production code is replaced.
import { describe, expect, it } from 'vitest';
import { TRY } from '../../../src/core/config.js';
import type { Resolver } from '../../../src/core/guard.js';
import { fetchFollowing, fetchOnce, type FetchDeps } from '../../../src/worker/fetcher.js';

const DNS: Record<string, string[]> = {
  'public.example': ['93.184.215.34'],
  'private.example': ['10.0.0.7'],
  'mixed.example': ['93.184.215.34', '127.0.0.1'],
};
const resolver: Resolver = { resolve: async (host) => DNS[host] ?? Promise.reject(new Error('no such host')) };

type Route = (url: URL, init: RequestInit) => Response;
function network(routes: Record<string, Route>): { deps: FetchDeps; seen: Array<{ url: string; init: RequestInit }> } {
  const seen: Array<{ url: string; init: RequestInit }> = [];
  const fetchFn = (async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = new URL(String(input));
    seen.push({ url: url.href, init: init ?? {} });
    const route = routes[url.href];
    if (route === undefined) throw new Error(`unexpected fetch ${url.href}`);
    return route(url, init ?? {});
  }) as typeof fetch;
  return { deps: { fetch: fetchFn, resolver }, seen };
}
const html = (body: string): Route => () => new Response(body, { headers: { 'Content-Type': 'text/html; charset=utf-8', 'Set-Cookie': 'a=1' } });
const redirect = (to: string): Route => () => new Response(null, { status: 302, headers: { Location: to } });

describe('fetchOnce', () => {
  it('fetches a public page with GET, manual redirects and no credentials', async () => {
    const { deps, seen } = network({ 'https://public.example/': html('<p>hi</p>') });
    const r = await fetchOnce('https://public.example/', 'document', deps);
    expect(r).toMatchObject({ type: 'ok', status: 200, contentType: 'text/html' });
    const init = seen[0]?.init;
    expect(init?.method).toBe('GET');
    expect(init?.redirect).toBe('manual');
    expect(Object.keys(init?.headers ?? {}).sort()).toEqual(['Accept', 'User-Agent']);
  });

  it('refuses before any fetch when a DNS answer is private', async () => {
    const { deps, seen } = network({});
    expect(await fetchOnce('https://private.example/', 'document', deps)).toMatchObject({ type: 'refused', reason: expect.stringMatching(/private/) });
    expect(await fetchOnce('https://mixed.example/', 'document', deps)).toMatchObject({ type: 'refused' });
    expect(await fetchOnce('http://169.254.169.254/latest/meta-data/', 'document', deps)).toMatchObject({ type: 'refused' });
    expect(seen).toEqual([]);
  });

  it('refuses content types that do not fit the request', async () => {
    const { deps } = network({ 'https://public.example/x': () => new Response('{}', { headers: { 'Content-Type': 'application/json' } }) });
    expect(await fetchOnce('https://public.example/x', 'document', deps)).toMatchObject({ type: 'refused', reason: expect.stringMatching(/application\/json/) });
    expect(await fetchOnce('https://public.example/x', 'stylesheet', deps)).toMatchObject({ type: 'refused' });
    expect(await fetchOnce('https://public.example/x', 'data', deps)).toMatchObject({ type: 'ok' });
  });

  it('refuses a body over the cap, declared or streamed', async () => {
    const big = new Uint8Array(TRY.fetch.maxHtmlBytes + 1);
    const { deps } = network({
      'https://public.example/declared': () => new Response(big, { headers: { 'Content-Type': 'text/html', 'Content-Length': String(big.length) } }),
      'https://public.example/streamed': () => new Response(new Blob([big]).stream(), { headers: { 'Content-Type': 'text/html' } }),
    });
    expect(await fetchOnce('https://public.example/declared', 'document', deps)).toMatchObject({ type: 'refused', reason: expect.stringMatching(/larger than/) });
    expect(await fetchOnce('https://public.example/streamed', 'document', deps)).toMatchObject({ type: 'refused', reason: expect.stringMatching(/larger than/) });
  });

  it('reports a redirect without following it', async () => {
    const { deps, seen } = network({ 'https://public.example/old': redirect('/new') });
    expect(await fetchOnce('https://public.example/old', 'document', deps)).toEqual({ type: 'redirect', status: 302, location: '/new' });
    expect(seen).toHaveLength(1);
  });
});

describe('fetchFollowing', () => {
  it('follows public redirects, re-checking each hop', async () => {
    const { deps } = network({ 'https://public.example/a': redirect('/b'), 'https://public.example/b': html('ok') });
    const r = await fetchFollowing('https://public.example/a', 'document', deps);
    expect(r.url).toBe('https://public.example/b');
    expect(r.result.type).toBe('ok');
  });

  it('refuses a redirect from a public host to a private one, before fetching it', async () => {
    const { deps, seen } = network({
      'https://public.example/to-name': redirect('https://private.example/'),
      'https://public.example/to-literal': redirect('http://127.0.0.1/'),
      'https://public.example/to-metadata': redirect('http://[fd00:ec2::254]/'),
    });
    for (const from of ['to-name', 'to-literal', 'to-metadata']) {
      expect((await fetchFollowing(`https://public.example/${from}`, 'document', deps)).result.type).toBe('refused');
    }
    expect(seen.map((s) => s.url).every((u) => u.startsWith('https://public.example/'))).toBe(true);
  });

  it('stops a redirect loop at the hop cap', async () => {
    // The route gives up after twenty hops, so a fetcher that never stops fails here rather than hanging.
    const { deps, seen } = network({ 'https://public.example/loop': () => (seen.length > 20 ? new Response('loop', { status: 508 }) : redirect('/loop')(new URL('https://public.example/'), {})) });
    const r = await fetchFollowing('https://public.example/loop', 'document', deps);
    expect(r.result).toMatchObject({ type: 'refused', reason: expect.stringMatching(/redirect/) });
    expect(seen).toHaveLength(TRY.fetch.maxRedirects + 1);
  });

  it('refuses a redirect to another scheme or port', async () => {
    const { deps } = network({ 'https://public.example/ftp': redirect('ftp://public.example/'), 'https://public.example/port': redirect('https://public.example:8443/') });
    expect((await fetchFollowing('https://public.example/ftp', 'document', deps)).result.type).toBe('refused');
    expect((await fetchFollowing('https://public.example/port', 'document', deps)).result.type).toBe('refused');
  });
});

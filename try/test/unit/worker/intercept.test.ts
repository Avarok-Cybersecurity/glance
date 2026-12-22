// What the cloud browser may load: the interception policy against recorded paused requests
// (plain objects implementing PausedRequest) and a fake network.
import { describe, expect, it } from 'vitest';
import { TRY } from '../../../src/core/config.js';
import type { FetchDeps } from '../../../src/worker/fetcher.js';
import { answer, newInterceptState, type PausedRequest } from '../../../src/worker/intercept.js';

const deps: FetchDeps = {
  resolver: { resolve: async (host) => (host === 'site.example' ? ['93.184.215.34'] : ['10.1.1.1']) },
  fetch: (async (input: RequestInfo | URL) => {
    const url = new URL(String(input));
    if (url.pathname === '/moved') return new Response(null, { status: 301, headers: { Location: 'https://lan.example/' } });
    if (url.pathname === '/next') return new Response(null, { status: 302, headers: { Location: '/style.css' } });
    const type = url.pathname.endsWith('.css') ? 'text/css' : url.pathname.endsWith('.png') ? 'image/png' : url.pathname.endsWith('.js') ? 'text/javascript' : 'text/html';
    return new Response('x', { headers: { 'Content-Type': type } });
  }) as typeof fetch,
};

interface Outcome { kind: 'respond' | 'abort' | 'local'; status?: number; headers?: Record<string, string> }
function paused(over: Partial<PausedRequest>): { req: PausedRequest; outcome: () => Outcome | undefined } {
  let outcome: Outcome | undefined;
  const req: PausedRequest = {
    url: 'https://site.example/', method: 'GET', resourceType: 'Document', mainDocument: true, redirects: 0,
    respond: async (r) => { outcome = { kind: 'respond', status: r.status, headers: r.headers }; },
    abort: async () => { outcome = { kind: 'abort' }; },
    proceedLocal: async () => { outcome = { kind: 'local' }; },
    ...over,
  };
  return { req, outcome: () => outcome };
}

describe('answer', () => {
  it('answers the page and its styles, images and scripts through the guarded fetcher', async () => {
    const state = newInterceptState();
    for (const [url, type] of [['https://site.example/', 'Document'], ['https://site.example/a.css', 'Stylesheet'], ['https://site.example/a.png', 'Image'], ['https://site.example/a.js', 'Script']] as const) {
      const p = paused({ url, resourceType: type, mainDocument: type === 'Document' });
      await answer(p.req, state, deps);
      expect(p.outcome()).toMatchObject({ kind: 'respond', status: 200 });
    }
    expect([...state.captured.keys()]).toEqual(['https://site.example/a.css', 'https://site.example/a.png']);
  });

  it('never fetches media, sockets, frames inside the page, or non-GET requests', async () => {
    const state = newInterceptState();
    for (const over of [{ resourceType: 'Media', mainDocument: false }, { resourceType: 'WebSocket', mainDocument: false }, { resourceType: 'Document', mainDocument: false }, { resourceType: 'XHR', method: 'POST', mainDocument: false }]) {
      const p = paused(over);
      await answer(p.req, state, deps);
      expect(p.outcome()?.kind).toBe('abort');
    }
    expect(state.requests).toBe(0);
  });

  it('lets data: and blob: URLs load locally', async () => {
    const p = paused({ url: 'data:image/png;base64,AA==', resourceType: 'Image', mainDocument: false });
    await answer(p.req, newInterceptState(), deps);
    expect(p.outcome()?.kind).toBe('local');
  });

  it('passes a checked redirect to the browser and refuses one to a private host', async () => {
    const ok = paused({ url: 'https://site.example/next', resourceType: 'Stylesheet', mainDocument: false });
    await answer(ok.req, newInterceptState(), deps);
    expect(ok.outcome()).toMatchObject({ kind: 'respond', status: 302, headers: { Location: 'https://site.example/style.css' } });
    const state = newInterceptState();
    const bad = paused({ url: 'https://site.example/moved' });
    await answer(bad.req, state, deps);
    const hop = paused({ url: 'https://lan.example/', redirects: 1 });
    await answer(hop.req, state, deps);
    expect(hop.outcome()?.kind).toBe('abort');
    expect(state.documentRefusal).toMatch(/private/);
  });

  it('stops a redirect chain at the hop cap', async () => {
    const state = newInterceptState();
    const p = paused({ url: 'https://site.example/next', redirects: TRY.fetch.maxRedirects, resourceType: 'Stylesheet', mainDocument: false });
    await answer(p.req, state, deps);
    expect(p.outcome()?.kind).toBe('abort');
  });

  it('stops after the request cap', async () => {
    const state = newInterceptState();
    state.requests = TRY.render.maxRequests;
    const p = paused({ url: 'https://site.example/a.png', resourceType: 'Image', mainDocument: false });
    await answer(p.req, state, deps);
    expect(p.outcome()?.kind).toBe('abort');
  });
});

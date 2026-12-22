import { describe, expect, it } from 'vitest';
import { CrawlQueue } from '../../src/core/crawl.js';
import { runCrawl, type PageEvent } from '../../src/core/crawl-run.js';

const START = new URL('https://site.test/');

/** A site where page /n links to /n-0 … /n-(fanout-1); every scan resolves after `delay` macrotasks. */
function fakeSite(fanout: number, opts: { fail?: (path: string) => boolean; redirect?: Record<string, string> } = {}) {
  const state = { inFlight: 0, maxInFlight: 0, started: [] as string[] };
  const scan = async (url: URL, signal: AbortSignal): Promise<{ finalUrl: URL; links: readonly string[] }> => {
    expect(signal).toBeInstanceOf(AbortSignal);
    state.started.push(url.pathname);
    state.inFlight++;
    state.maxInFlight = Math.max(state.maxInFlight, state.inFlight);
    await new Promise((r) => setTimeout(r, 1 + (state.started.length % 3)));
    state.inFlight--;
    if (opts.fail?.(url.pathname) === true) throw new Error(`boom ${url.pathname}`);
    const target = opts.redirect?.[url.pathname];
    const finalUrl = target === undefined ? url : new URL(target, url);
    const base = finalUrl.pathname === '/' ? '' : finalUrl.pathname;
    return { finalUrl, links: Array.from({ length: fanout }, (_, i) => `${base}/${i}`) };
  };
  return { state, scan };
}

describe('runCrawl', () => {
  it('never has more than `concurrency` scans in flight', async () => {
    const site = fakeSite(4);
    const events: PageEvent[] = [];
    const result = await runCrawl({ queue: new CrawlQueue(START, 30, () => true), concurrency: 3, signal: new AbortController().signal, scan: site.scan, onPage: (e) => events.push(e) });
    expect(site.state.maxInFlight).toBe(3);
    expect(result).toEqual({ scanned: 30, failed: 0, cancelled: false });
    expect(events).toHaveLength(30);
  });

  it('respects the page cap end to end and starts scans in BFS order', async () => {
    const serial = fakeSite(3);
    const result = await runCrawl({ queue: new CrawlQueue(START, 7, () => true), concurrency: 1, signal: new AbortController().signal, scan: serial.scan, onPage: () => undefined });
    expect(result.scanned).toBe(7);
    expect(serial.state.started).toEqual(['/', '/0', '/1', '/2', '/0/0', '/0/1', '/0/2']);
    // With scans in parallel, completion order decides which page's links queue first, but a
    // level is still started before the next one.
    const parallel = fakeSite(3);
    const r2 = await runCrawl({ queue: new CrawlQueue(START, 9, () => true), concurrency: 2, signal: new AbortController().signal, scan: parallel.scan, onPage: () => undefined });
    expect(r2.scanned).toBe(9);
    expect(parallel.state.started.slice(0, 4)).toEqual(['/', '/0', '/1', '/2']);
    expect(parallel.state.started.slice(4).every((p) => p.split('/').length === 3)).toBe(true);
  });

  it('stops starting scans after abort, awaits those in flight and reports cancelled', async () => {
    const site = fakeSite(5);
    const controller = new AbortController();
    let pages = 0;
    const result = await runCrawl({
      queue: new CrawlQueue(START, 100, () => true),
      concurrency: 3,
      signal: controller.signal,
      scan: site.scan,
      onPage: () => {
        pages++;
        if (pages === 4) controller.abort();
      },
    });
    expect(result.cancelled).toBe(true);
    expect(site.state.inFlight).toBe(0);
    expect(site.state.started.length).toBe(result.scanned + result.failed);
    expect(site.state.started.length).toBeLessThanOrEqual(4 + 2);
  });

  it('reports a failing scan and carries on', async () => {
    const site = fakeSite(2, { fail: (p) => p === '/0' });
    const events: PageEvent[] = [];
    const result = await runCrawl({ queue: new CrawlQueue(START, 5, () => true), concurrency: 2, signal: new AbortController().signal, scan: site.scan, onPage: (e) => events.push(e) });
    expect(result).toEqual({ scanned: 4, failed: 1, cancelled: false });
    const failure = events.find((e) => !e.ok);
    expect(failure?.url.pathname).toBe('/0');
    expect(site.state.started).toEqual(['/', '/0', '/1', '/1/0', '/1/1']);
  });

  it('does not scan a redirect target twice', async () => {
    const site = fakeSite(0, { redirect: { '/': '/home' } });
    const scanned: string[] = [];
    const scan = async (url: URL, signal: AbortSignal) => {
      scanned.push(url.pathname);
      const r = await site.scan(url, signal);
      return { finalUrl: r.finalUrl, links: url.pathname === '/' ? ['/home', '/about'] : [] };
    };
    await runCrawl({ queue: new CrawlQueue(START, 10, () => true), concurrency: 1, signal: new AbortController().signal, scan, onPage: () => undefined });
    expect(scanned).toEqual(['/', '/about']);
  });

  it('throws an onPage error after the scans in flight settle', async () => {
    const site = fakeSite(3);
    const run = runCrawl({ queue: new CrawlQueue(START, 10, () => true), concurrency: 2, signal: new AbortController().signal, scan: site.scan, onPage: () => { throw new Error('ui broke'); } });
    await expect(run).rejects.toThrow('ui broke');
    expect(site.state.inFlight).toBe(0);
    await expect(runCrawl({ queue: new CrawlQueue(START, 1, () => true), concurrency: 0, signal: new AbortController().signal, scan: site.scan, onPage: () => undefined })).rejects.toThrow(/concurrency/);
  });
});

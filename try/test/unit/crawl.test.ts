import { describe, expect, it } from 'vitest';
import { TRY } from '../../src/core/config.js';
import { CrawlQueue, normalizeLink, parsePageCap, sameOrigin } from '../../src/core/crawl.js';

const START = new URL('https://site.test/');
const all = (): boolean => true;
const drain = (q: CrawlQueue): string[] => {
  const out: string[] = [];
  for (let u = q.next(); u !== undefined; u = q.next()) out.push(u.pathname);
  return out;
};

describe('parsePageCap', () => {
  it('accepts 1..maxPages as number or numeric string', () => {
    expect(parsePageCap(TRY.crawl.defaultPages)).toBe(25);
    expect(parsePageCap('25')).toBe(25);
    expect(parsePageCap(1)).toBe(1);
    expect(parsePageCap(TRY.crawl.maxPages)).toBe(100);
  });

  it('refuses everything else with a readable message', () => {
    for (const bad of [0, 101, -1, 2.5, NaN, '101', '', '1e2', 'ten', null, undefined, {}, '2.0']) {
      expect(() => parsePageCap(bad), String(bad)).toThrow(/whole number from 1 to 100/);
    }
  });
});

describe('normalizeLink', () => {
  it('resolves, drops the fragment and keeps the query', () => {
    expect(normalizeLink('../b?x=1#top', new URL('https://site.test/a/c'))?.href).toBe('https://site.test/b?x=1');
  });

  it('skips non-http schemes and non-page extensions', () => {
    for (const href of ['mailto:a@b.c', 'javascript:void(0)', 'tel:1', '/doc.PDF', '/a.zip', '/i.png', '/s.css?v=1', '/f.woff2', '/feed.xml', 'http://[']) {
      expect(normalizeLink(href, START), href).toBeUndefined();
    }
    expect(normalizeLink('/page.html', START)?.pathname).toBe('/page.html');
    expect(normalizeLink('/v1.2/', START)?.pathname).toBe('/v1.2/');
  });

  it('sameOrigin compares scheme, host and port', () => {
    expect(sameOrigin(new URL('https://site.test/a'), new URL('https://site.test/b'))).toBe(true);
    expect(sameOrigin(new URL('http://site.test/'), new URL('https://site.test/'))).toBe(false);
    expect(sameOrigin(new URL('https://www.site.test/'), new URL('https://site.test/'))).toBe(false);
  });
});

describe('CrawlQueue', () => {
  it('shows as upcoming only what the cap still lets it scan, in order', () => {
    const q = new CrawlQueue(START, 3, all);
    expect(q.upcoming().map((u) => u.pathname)).toEqual(['/']);
    q.next();
    q.offer(['/a', '/b', '/c', '/d'], START);
    expect(q.upcoming().map((u) => u.pathname)).toEqual(['/a', '/b']);
    q.next();
    expect(q.upcoming().map((u) => u.pathname)).toEqual(['/b']);
    q.next();
    expect(q.upcoming()).toEqual([]);
  });

  it('walks a link graph breadth-first, start page first', () => {
    const graph: Record<string, string[]> = { '/': ['/a', '/b'], '/a': ['/a1', '/a2'], '/b': ['/b1'], '/a1': [], '/a2': [], '/b1': ['/'] };
    const q = new CrawlQueue(START, 10, all);
    const order: string[] = [];
    for (let u = q.next(); u !== undefined; u = q.next()) {
      order.push(u.pathname);
      q.offer(graph[u.pathname] ?? [], u);
    }
    expect(order).toEqual(['/', '/a', '/b', '/a1', '/a2', '/b1']);
  });

  it('keeps to the start origin and counts the rest', () => {
    const q = new CrawlQueue(START, 10, all);
    q.offer(['https://other.test/', 'http://site.test/x', 'https://other.test/', '/same'], START);
    expect(q.skipped).toEqual({ offOrigin: 2, disallowed: 0 });
    expect(drain(q)).toEqual(['/', '/same']);
  });

  it('skips and counts pages robots.txt disallows', () => {
    const q = new CrawlQueue(START, 10, (u) => !u.pathname.startsWith('/private'));
    q.offer(['/private/a', '/public', '/private/b'], START);
    expect(q.skipped.disallowed).toBe(2);
    expect(drain(q)).toEqual(['/', '/public']);
    const blocked = new CrawlQueue(START, 10, () => false);
    expect(blocked.next()).toBeUndefined();
    expect(blocked.skipped.disallowed).toBe(1);
  });

  it('dedupes, ignoring fragments, including the start page', () => {
    const q = new CrawlQueue(new URL('https://site.test/#intro'), 10, all);
    q.offer(['/', '/#x', '/a#1', '/a#2', '/a', '/a?q=1'], START);
    expect(q.pending).toBe(3);
    expect(drain(q)).toEqual(['/', '/a', '/a']);
  });

  it('markSeen keeps a redirect target from being scanned again', () => {
    const q = new CrawlQueue(START, 10, all);
    q.next();
    q.markSeen(new URL('https://site.test/home#top'));
    q.offer(['/home', '/other'], START);
    expect(drain(q)).toEqual(['/other']);
  });

  it('stops at the cap', () => {
    const q = new CrawlQueue(START, 2, all);
    q.offer(['/a', '/b', '/c'], START);
    expect(drain(q)).toEqual(['/', '/a']);
    expect(q.taken).toBe(2);
    expect(q.pending).toBe(2);
    expect(() => new CrawlQueue(START, 0, all)).toThrow();
    expect(() => new CrawlQueue(START, TRY.crawl.maxPages + 1, all)).toThrow();
  });
});

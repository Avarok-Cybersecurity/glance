// The breadth-first crawl queue of the page's client. The Worker enforces the same page cap
// independently; this module only decides which page is scanned next.
import { TRY } from './config.js';

const SKIP = new Set<string>(TRY.crawl.skipExtensions);

/** The visitor's page count: a whole number from 1 to TRY.crawl.maxPages, given as number or numeric string. */
export function parsePageCap(input: unknown): number {
  const message = `The number of pages must be a whole number from 1 to ${TRY.crawl.maxPages}.`;
  let n: number;
  if (typeof input === 'number') n = input;
  else if (typeof input === 'string' && /^\s*[0-9]+\s*$/.test(input)) n = Number(input.trim());
  else throw new Error(message);
  if (!Number.isInteger(n) || n < 1 || n > TRY.crawl.maxPages) throw new Error(message);
  return n;
}

/** `href` resolved against `base`, without fragment; undefined when it is not an http(s) page. */
export function normalizeLink(href: string, base: URL): URL | undefined {
  let url: URL;
  try {
    url = new URL(href, base);
  } catch {
    return undefined;
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return undefined;
  url.hash = '';
  const last = url.pathname.slice(url.pathname.lastIndexOf('/') + 1);
  const dot = last.lastIndexOf('.');
  if (dot > 0 && SKIP.has(last.slice(dot + 1).toLowerCase())) return undefined;
  return url;
}

export function sameOrigin(a: URL, b: URL): boolean {
  return a.origin === b.origin;
}

const key = (url: URL): string => {
  const copy = new URL(url.href);
  copy.hash = '';
  return copy.href;
};

/**
 * FIFO queue of same-origin pages, each offered at most once. `allowed` (robots.txt) applies to
 * every page including the start, since a crawl is a robot. `next()` stops at `cap` pages taken.
 */
export class CrawlQueue {
  readonly #start: URL;
  readonly #cap: number;
  readonly #allowed: (url: URL) => boolean;
  readonly #queue: URL[] = [];
  readonly #seen = new Set<string>();
  #taken = 0;
  #offOrigin = 0;
  #disallowed = 0;

  constructor(start: URL, cap: number, allowed: (url: URL) => boolean) {
    if (!Number.isInteger(cap) || cap < 1 || cap > TRY.crawl.maxPages) throw new Error(`crawl cap must be an integer from 1 to ${TRY.crawl.maxPages}, got ${cap}`);
    this.#start = new URL(key(start));
    this.#cap = cap;
    this.#allowed = allowed;
    this.#consider(this.#start);
  }

  #consider(url: URL): void {
    const k = key(url);
    if (this.#seen.has(k)) return;
    this.#seen.add(k);
    if (!sameOrigin(url, this.#start)) {
      this.#offOrigin++;
      return;
    }
    if (!this.#allowed(url)) {
      this.#disallowed++;
      return;
    }
    this.#queue.push(url);
  }

  /** The next page to scan, or undefined once `cap` pages were taken or nothing is left. */
  next(): URL | undefined {
    if (this.#taken >= this.#cap) return undefined;
    const url = this.#queue.shift();
    if (url !== undefined) this.#taken++;
    return url;
  }

  /** Queues the page links of a scanned page, resolved against `base` (the page's final address). */
  offer(links: readonly string[], base: URL): void {
    for (const href of links) {
      const url = normalizeLink(href, base);
      if (url !== undefined) this.#consider(url);
    }
  }

  /** Records a page as visited without queueing it, e.g. the target a scanned page redirected to. */
  markSeen(url: URL): void {
    this.#seen.add(key(url));
  }

  /** The pages that will be scanned next, in order: the queue up to what the cap still allows. */
  upcoming(): readonly URL[] {
    return this.#queue.slice(0, Math.max(0, this.#cap - this.#taken));
  }

  get taken(): number {
    return this.#taken;
  }

  get pending(): number {
    return this.#queue.length;
  }

  get skipped(): { offOrigin: number; disallowed: number } {
    return { offOrigin: this.#offOrigin, disallowed: this.#disallowed };
  }
}

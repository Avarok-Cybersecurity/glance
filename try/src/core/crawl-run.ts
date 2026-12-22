// The crawl loop: scans pages from a CrawlQueue with a bounded number in flight, feeds each
// page's links back into the queue, and stops starting scans once the signal aborts. The scan
// itself is injected, so the loop holds no I/O.
import type { CrawlQueue } from './crawl.js';

export type PageEvent = { url: URL; ok: true; finalUrl: URL } | { url: URL; ok: false; error: unknown };

export interface CrawlRunOptions {
  queue: CrawlQueue;
  concurrency: number;
  signal: AbortSignal;
  scan: (url: URL, signal: AbortSignal) => Promise<{ finalUrl: URL; links: readonly string[] }>;
  onPage: (event: PageEvent) => void;
}

export interface CrawlRunResult {
  scanned: number;
  failed: number;
  cancelled: boolean;
}

/**
 * Runs the crawl to its end. A failed scan is reported through onPage and the crawl goes on. An
 * error thrown by onPage (or by the queue) is not a page failure: no further scan starts, the
 * scans in flight are awaited, and the first such error is thrown.
 */
export async function runCrawl(opts: CrawlRunOptions): Promise<CrawlRunResult> {
  const { queue, concurrency, signal, scan, onPage } = opts;
  if (!Number.isInteger(concurrency) || concurrency < 1) throw new Error(`crawl concurrency must be a positive integer, got ${concurrency}`);
  let active = 0;
  let scanned = 0;
  let failed = 0;
  let fatal: { error: unknown } | undefined;
  let wake: () => void = () => undefined;

  const one = async (url: URL): Promise<void> => {
    try {
      let event: PageEvent;
      try {
        const result = await scan(url, signal);
        event = { url, ok: true, finalUrl: result.finalUrl };
        queue.markSeen(result.finalUrl);
        queue.offer(result.links, result.finalUrl);
        scanned++;
      } catch (error) {
        event = { url, ok: false, error };
        failed++;
      }
      onPage(event);
    } catch (error) {
      fatal ??= { error };
    } finally {
      active--;
      wake();
    }
  };

  for (;;) {
    while (!signal.aborted && fatal === undefined && active < concurrency) {
      const url = queue.next();
      if (url === undefined) break;
      active++;
      void one(url);
    }
    if (active === 0) break;
    await new Promise<void>((resolve) => {
      wake = resolve;
    });
  }
  if (fatal !== undefined) throw fatal.error;
  return { scanned, failed, cancelled: signal.aborted };
}

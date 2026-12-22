// One Durable Object instance per crawl: the server's own count of the crawl's pages, its
// origin and its robots.txt rules. The page's client stops at the cap too; this is what makes the
// cap hold against a client that does not. The instance deletes itself when the crawl expires.
import { DurableObject } from 'cloudflare:workers';
import type { Env } from './env.js';
import { admit, type Admission, type CrawlState } from './ledger-logic.js';

export type { Admission, CrawlState };

const KEY = 'crawl';

export class CrawlLedger extends DurableObject<Env> {
  async init(state: CrawlState): Promise<void> {
    if ((await this.ctx.storage.get(KEY)) !== undefined) throw new Error('crawl id reused');
    await this.ctx.storage.put(KEY, state);
    await this.ctx.storage.setAlarm(state.expires * 1000);
  }

  async admit(url: string, nowSeconds: number): Promise<Admission> {
    const state = await this.ctx.storage.get<CrawlState>(KEY);
    if (state === undefined) return { ok: false, error: 'expired', message: 'This crawl has expired. Start a new one.' };
    const next = admit(state, new URL(url), nowSeconds);
    if (next.admission.ok) await this.ctx.storage.put(KEY, next.state);
    return next.admission;
  }

  override async alarm(): Promise<void> {
    await this.ctx.storage.deleteAll();
  }
}

export function crawlStub(env: Env, id: string): DurableObjectStub<CrawlLedger> {
  return env.CRAWLS.get(env.CRAWLS.idFromName(id));
}

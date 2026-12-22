// Where snapshots live: one Durable Object per scan (idFromName(scan id)), SQLite storage, so a
// snapshot written by one request is there for the next, on any machine, until it expires. The
// Cache API was used first and was not that: a put is per data centre, need not be visible to the
// next request, and may be evicted at any time (a frame answered "expired" right after its render).
// Values are split into chunks under SQLite's 2 MB row limit. An alarm at the expiry deletes
// everything, and nothing is served past it even before the alarm runs.
import { DurableObject } from 'cloudflare:workers';
import { TRY } from '../core/config.js';
import { chunk, CHUNK_BYTES } from './chunk.js';
import type { Env } from './env.js';
import type { Store } from './snapshot.js';
import { ID_PATTERN } from './token.js';

export interface StoredValue {
  contentType: string;
  body: ArrayBuffer;
}

export class SnapshotStore extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.storage.sql.exec(`CREATE TABLE IF NOT EXISTS parts (key TEXT NOT NULL, n INTEGER NOT NULL, type TEXT NOT NULL,
      expires INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY (key, n))`);
  }

  async put(key: string, contentType: string, body: ArrayBuffer, expiresMs: number): Promise<void> {
    const pieces = chunk(new Uint8Array(body), CHUNK_BYTES);
    this.ctx.storage.transactionSync(() => {
      this.ctx.storage.sql.exec('DELETE FROM parts WHERE key = ?', key);
      pieces.forEach((p, n) => this.ctx.storage.sql.exec('INSERT INTO parts VALUES (?, ?, ?, ?, ?)', key, n, contentType, expiresMs, p.slice().buffer));
    });
    const alarm = await this.ctx.storage.getAlarm();
    if (alarm === null || alarm > expiresMs) await this.ctx.storage.setAlarm(expiresMs);
  }

  async get(key: string, nowMs: number): Promise<StoredValue | null> {
    const rows = this.ctx.storage.sql.exec<{ type: string; expires: number; data: ArrayBuffer }>(
      'SELECT type, expires, data FROM parts WHERE key = ? ORDER BY n', key).toArray();
    const first = rows[0];
    if (first === undefined || first.expires <= nowMs) return null;
    const body = new Uint8Array(rows.reduce((sum, r) => sum + r.data.byteLength, 0));
    let at = 0;
    for (const r of rows) {
      body.set(new Uint8Array(r.data), at);
      at += r.data.byteLength;
    }
    return { contentType: first.type, body: body.buffer };
  }

  override async alarm(): Promise<void> {
    await this.ctx.storage.deleteAll();
  }
}

/** The Store the routes use (snapshot.ts): keys are "<scan id>/<part>", each scan in its own object. */
export function durableStore(ns: DurableObjectNamespace<SnapshotStore>, nowMs: () => number): Store {
  const stub = (key: string): DurableObjectStub<SnapshotStore> => {
    const id = key.split('/', 1)[0] ?? '';
    if (!ID_PATTERN.test(id)) throw new Error(`a snapshot key must start with a scan id, got "${key}"`);
    return ns.get(ns.idFromName(id));
  };
  return {
    async put(key, res) {
      const type = res.headers.get('Content-Type');
      if (type === null) throw new Error(`a snapshot value for ${key} has no content type`);
      await stub(key).put(key, type, await res.arrayBuffer(), nowMs() + TRY.snapshot.ttlSeconds * 1000);
    },
    async match(key) {
      const value = await stub(key).get(key, nowMs());
      return value === null ? undefined : new Response(value.body, { headers: { 'Content-Type': value.contentType } });
    },
  };
}

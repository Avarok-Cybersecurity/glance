// axe.utils.queue (api-utils.md, plugin example): deferred tasks run together; `then` gets every
// result in the order deferred, `catch` the first error; `abort` stops the queue.

type Task = (resolve: (v: unknown) => void, reject: (e: unknown) => void) => void;

export interface Queue {
  defer(fn: Task): Queue;
  then(cb: (results: unknown[]) => void): Queue;
  catch(cb: (err: unknown) => void): Queue;
  abort(err?: unknown): unknown[];
}

export function queue(): Queue {
  const results: unknown[] = [];
  let pending = 0;
  let started = 0;
  let failed: { err: unknown } | null = null;
  let onDone: ((r: unknown[]) => void) | null = null;
  let onFail: ((err: unknown) => void) | null = null;
  let delivered = false;
  const fail = (e: unknown): void => {
    if (failed !== null) return;
    failed = { err: e };
    if (onFail !== null) { delivered = true; onFail(e); return; }
    // Never swallowed: an error nobody catches by the next microtask is thrown from there.
    queueMicrotask(() => { if (!delivered) throw e; });
  };
  const settle = (): void => {
    if (failed === null && pending === 0 && onDone !== null) {
      const cb = onDone;
      onDone = null;
      cb(results);
    }
  };
  const q: Queue = {
    defer(fn: Task): Queue {
      if (failed !== null) return q;
      const at = started++;
      pending++;
      fn(
        (v) => { results[at] = v; pending--; settle(); },
        fail,
      );
      return q;
    },
    then(cb: (results: unknown[]) => void): Queue {
      onDone = cb;
      settle();
      return q;
    },
    catch(cb: (err: unknown) => void): Queue {
      onFail = cb;
      if (failed !== null && !delivered) { delivered = true; cb((failed as { err: unknown }).err); }
      return q;
    },
    abort(err?: unknown): unknown[] {
      failed = { err };
      delivered = true;
      onDone = null;
      return results;
    },
  };
  return q;
}

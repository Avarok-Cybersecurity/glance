// What the cloud browser may load. Every request the rendered page makes is paused and answered
// here: through the guarded fetcher (fetcher.ts), or refused. The browser itself never reaches
// the network (browser.ts also launches it with an empty outbound allow-list). Styles, images and
// fonts the page loaded are kept for the snapshot, within TRY.render caps.
import { TRY } from '../core/config.js';
import { resolveRedirect } from '../core/guard.js';
import { fetchOnce, type FetchDeps, type Kind } from './fetcher.js';

/** The part of a paused browser request this policy needs (puppeteer's HTTPRequest, adapted). */
export interface PausedRequest {
  url: string;
  method: string;
  /** Chrome DevTools resource type: Document, Stylesheet, Image, Font, Script, XHR, Fetch, Media, … */
  resourceType: string;
  /** A navigation of the page itself (not of a frame inside it). */
  mainDocument: boolean;
  /** Redirects already taken to reach this request. */
  redirects: number;
  respond(r: { status: number; contentType: string; headers: Record<string, string>; body: Uint8Array }): Promise<void>;
  abort(): Promise<void>;
  /** Lets a data: or blob: URL load: the browser has it already, no network is involved. */
  proceedLocal(): Promise<void>;
}

export interface Captured {
  kind: 'stylesheet' | 'image' | 'font';
  contentType: string;
  body: Uint8Array;
}

export interface InterceptState {
  requests: number;
  bytes: number;
  snapshotBytes: number;
  captured: Map<string, Captured>;
  /** Why the page itself could not be loaded, when it could not. */
  documentRefusal: string | undefined;
  /** Requests that failed unexpectedly (not refusals); the render logs the count and the first message. */
  failures: number;
  firstFailure: string | undefined;
}

export function newInterceptState(): InterceptState {
  return { requests: 0, bytes: 0, snapshotBytes: 0, captured: new Map(), documentRefusal: undefined, failures: 0, firstFailure: undefined };
}

/** Frames inside the page are not rendered: the snapshot keeps the frame element, not its content. */
function kindOf(r: PausedRequest): Kind | undefined {
  switch (r.resourceType.toLowerCase()) {
    case 'document': return r.mainDocument ? 'document' : undefined;
    case 'stylesheet': return 'stylesheet';
    case 'image': return 'image';
    case 'font': return 'font';
    case 'script': return 'script';
    case 'xhr':
    case 'fetch': return 'data';
    // Media, WebSocket, EventSource, manifests, pings, prefetches: not needed to render, never fetched.
    default: return undefined;
  }
}

const KEEP: ReadonlySet<Kind> = new Set(['stylesheet', 'image', 'font']);
const EMPTY = new Uint8Array(0);

/** Answers one paused request. Never throws: a failure aborts the request and, for the page itself, is recorded. */
export async function answer(r: PausedRequest, state: InterceptState, deps: FetchDeps): Promise<void> {
  const refuse = async (reason: string): Promise<void> => {
    if (r.mainDocument) state.documentRefusal ??= reason;
    await r.abort();
  };
  try {
    if (/^(data|blob):/i.test(r.url)) return await r.proceedLocal();
    const kind = kindOf(r);
    if (kind === undefined) return await r.abort();
    if (r.method !== 'GET') return await refuse(`${r.method} requests are not made`);
    if (state.requests >= TRY.render.maxRequests) return await refuse('the page made too many requests');
    state.requests++;
    const got = await fetchOnce(r.url, kind, deps);
    if (got.type === 'refused') return await refuse(got.reason);
    if (got.type === 'redirect') {
      // The browser follows the redirect with a new request, which is paused and checked again.
      const next = resolveRedirect(new URL(r.url), got.location, r.redirects + 1);
      if (!next.ok) return await refuse(next.reason);
      return await r.respond({ status: got.status, contentType: 'text/plain', headers: { Location: next.url.href }, body: EMPTY });
    }
    state.bytes += got.body.byteLength;
    if (state.bytes > TRY.render.maxTotalBytes) return await refuse('the page is larger than Try now renders');
    if (KEEP.has(kind) && state.snapshotBytes + got.body.byteLength <= TRY.render.maxSnapshotBytes) {
      state.snapshotBytes += got.body.byteLength;
      state.captured.set(r.url, { kind: kind as Captured['kind'], contentType: got.contentType, body: got.body });
    }
    await r.respond({ status: got.status, contentType: got.contentType, headers: {}, body: got.body });
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    state.failures++;
    state.firstFailure ??= message;
    if (r.mainDocument) state.documentRefusal ??= `could not be loaded (${message})`;
    // The failure may have come from answering, so the request can be settled already; aborting
    // it then fails too, and that second failure says nothing new.
    await r.abort().catch(() => undefined);
  }
}

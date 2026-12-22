// The only way Try now reaches another site. Every request is checked by the guard (scheme,
// default port, host, every DNS answer public) before it is sent; redirects are never followed
// by fetch itself (redirect: 'manual'): the caller re-checks every hop. No cookie, credential or
// referrer is sent, only a user agent and an Accept header, and only GET. A response is refused
// unless its content type fits the kind of request and its body fits the size cap.
import { TRY } from '../core/config.js';
import { checkUrl, resolveRedirect, type Resolver } from '../core/guard.js';

export type Kind = 'document' | 'stylesheet' | 'image' | 'font' | 'script' | 'data' | 'robots';

const TYPES: Record<Kind, RegExp> = {
  document: /^(text\/html|application\/xhtml\+xml)$/,
  stylesheet: /^text\/css$/,
  image: /^image\/[a-z0-9.+-]+$/,
  // Servers label fonts inconsistently; octet-stream is accepted only for a font request.
  font: /^(font\/[a-z0-9.+-]+|application\/(x-)?font-[a-z0-9]+|application\/vnd\.ms-fontobject|application\/octet-stream)$/,
  script: /^(text|application)\/(x-)?(javascript|ecmascript)$/,
  data: /^(application\/([a-z0-9.+-]+\+)?json|text\/plain)$/,
  // RFC 9309 does not require a content type for robots.txt.
  robots: /^.*$/,
};

const CAPS: Record<Kind, number> = {
  document: TRY.fetch.maxHtmlBytes,
  stylesheet: TRY.fetch.maxAssetBytes,
  image: TRY.fetch.maxAssetBytes,
  font: TRY.fetch.maxAssetBytes,
  script: TRY.fetch.maxScriptBytes,
  data: TRY.fetch.maxScriptBytes,
  robots: TRY.crawl.robotsMaxBytes,
};

const ACCEPT: Record<Kind, string> = {
  document: 'text/html,application/xhtml+xml;q=0.9',
  stylesheet: 'text/css',
  image: 'image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8',
  font: 'font/woff2,font/woff;q=0.9,*/*;q=0.5',
  script: 'text/javascript,application/javascript',
  data: 'application/json,text/plain;q=0.9',
  robots: 'text/plain',
};

export type Fetched =
  | { type: 'redirect'; status: number; location: string | null }
  | { type: 'ok'; status: number; contentType: string; body: Uint8Array }
  | { type: 'refused'; reason: string };

export interface FetchDeps {
  fetch: typeof fetch;
  resolver: Resolver;
}

const REDIRECTS = new Set([301, 302, 303, 307, 308]);

/** Reads at most `max` bytes; undefined when the body is larger. */
async function readCapped(res: Response, max: number): Promise<Uint8Array | undefined> {
  const declared = Number(res.headers.get('Content-Length'));
  if (Number.isFinite(declared) && declared > max) {
    await res.body?.cancel();
    return undefined;
  }
  if (res.body === null) return new Uint8Array(0);
  const reader = res.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    total += value.byteLength;
    if (total > max) {
      await reader.cancel();
      return undefined;
    }
    chunks.push(value);
  }
  const out = new Uint8Array(total);
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.byteLength;
  }
  return out;
}

export function mediaType(header: string | null): string {
  return (header ?? '').split(';')[0]?.trim().toLowerCase() ?? '';
}

/** One request, no redirect followed. */
export async function fetchOnce(url: string, kind: Kind, deps: FetchDeps): Promise<Fetched> {
  const verdict = await checkUrl(url, deps.resolver);
  if (!verdict.ok) return { type: 'refused', reason: verdict.reason };
  let res: Response;
  try {
    res = await deps.fetch(verdict.url.href, {
      method: 'GET',
      redirect: 'manual',
      headers: { 'User-Agent': TRY.userAgent, Accept: ACCEPT[kind] },
      signal: AbortSignal.timeout(TRY.fetch.timeoutMs),
    });
  } catch (e) {
    return { type: 'refused', reason: `could not be fetched (${e instanceof Error ? e.message : String(e)})` };
  }
  if (REDIRECTS.has(res.status)) {
    await res.body?.cancel();
    return { type: 'redirect', status: res.status, location: res.headers.get('Location') };
  }
  const contentType = mediaType(res.headers.get('Content-Type'));
  if (!TYPES[kind].test(contentType)) {
    await res.body?.cancel();
    return { type: 'refused', reason: `content type "${contentType || 'none'}" is not accepted for ${kind === 'document' ? 'a page' : `a ${kind} request`}` };
  }
  const body = await readCapped(res, CAPS[kind]);
  if (body === undefined) return { type: 'refused', reason: `larger than ${Math.round(CAPS[kind] / 1024)} KiB` };
  return { type: 'ok', status: res.status, contentType, body };
}

/** Follows redirects itself, re-checking every hop, up to TRY.fetch.maxRedirects. */
export async function fetchFollowing(url: string, kind: Kind, deps: FetchDeps): Promise<{ url: string; result: Fetched }> {
  let current = url;
  for (let hops = 0; ; hops++) {
    const result = await fetchOnce(current, kind, deps);
    if (result.type !== 'redirect') return { url: current, result };
    const next = resolveRedirect(new URL(current), result.location, hops + 1);
    if (!next.ok) return { url: current, result: { type: 'refused', reason: next.reason } };
    current = next.url.href;
  }
}

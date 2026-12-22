// Response helpers and request checks shared by every /try/api/* route. No response from this
// Worker carries Access-Control-Allow-Origin: only pages of this site may use it.
import type { ApiError } from '../core/types.js';

const BASE_HEADERS: Readonly<Record<string, string>> = Object.freeze({
  'X-Content-Type-Options': 'nosniff',
  'Referrer-Policy': 'no-referrer',
});

/** JSON for the site's own client: never cached, never framed, readable by same-origin pages only. */
export function json(body: unknown, status: number): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      ...BASE_HEADERS,
      'Content-Type': 'application/json; charset=utf-8',
      'Cache-Control': 'no-store',
      'Cross-Origin-Resource-Policy': 'same-origin',
      'Content-Security-Policy': "default-src 'none'; frame-ancestors 'none'",
    },
  });
}

export function refuse(status: number, error: string, message: string, retryAfter?: number): Response {
  const res = json({ error, message } satisfies ApiError, status);
  if (retryAfter !== undefined) res.headers.set('Retry-After', String(retryAfter));
  return res;
}

/** An HTML page this Worker serves into a frame of this site, under its own policy. */
export function html(body: BodyInit, csp: string, cacheSeconds: number): Response {
  return new Response(body, {
    headers: {
      ...BASE_HEADERS,
      'Content-Type': 'text/html; charset=utf-8',
      'Content-Security-Policy': csp,
      'Cache-Control': cacheSeconds > 0 ? `private, max-age=${cacheSeconds}` : 'no-store',
      'Cross-Origin-Resource-Policy': 'same-origin',
    },
  });
}

/** Bytes served from a snapshot (an image of the scanned page, or its thumbnail). */
export function bytes(body: BodyInit, contentType: string, cacheSeconds: number, sameOriginOnly: boolean): Response {
  const headers: Record<string, string> = {
    ...BASE_HEADERS,
    'Content-Type': contentType,
    'Cache-Control': `private, max-age=${cacheSeconds}`,
    // An SVG opened on its own must not run script or load anything.
    'Content-Security-Policy': "default-src 'none'; style-src 'unsafe-inline'; sandbox",
  };
  // The scan frame is an opaque origin, so its images are cross-origin loads; the thumbnail is not.
  if (sameOriginOnly) headers['Cross-Origin-Resource-Policy'] = 'same-origin';
  return new Response(body, { headers });
}

/** What a route expects of the browser's fetch metadata. Absent headers (older browsers) pass. */
export interface Expect {
  sites: readonly string[];
  dests: readonly string[];
}

export const EXPECT = Object.freeze({
  api: { sites: ['same-origin'], dests: ['empty'] },
  frame: { sites: ['same-origin'], dests: ['iframe'] },
  thumbnail: { sites: ['same-origin'], dests: ['image'] },
  // Requested by the sandboxed scan frame, an opaque origin, so the site is not same-origin.
  asset: { sites: ['same-origin', 'same-site', 'cross-site'], dests: ['image'] },
} satisfies Record<string, Expect>);

/** Refuses a request whose Sec-Fetch-* headers show it did not come from this site's page. */
export function fetchMetadataRefusal(request: Request, expect: Expect): Response | undefined {
  const site = request.headers.get('Sec-Fetch-Site');
  const dest = request.headers.get('Sec-Fetch-Dest');
  if (site !== null && !expect.sites.includes(site)) return refuse(403, 'cross-site', 'This address only answers the Try now section of this site.');
  if (dest !== null && !expect.dests.includes(dest)) return refuse(403, 'wrong-destination', 'This address only answers the Try now section of this site.');
  return undefined;
}

/** A POST from this site's page: same origin (when the browser says so) and a JSON body. */
export function postRefusal(request: Request): Response | undefined {
  if (request.method !== 'POST') return refuse(405, 'method', 'Use POST.');
  const origin = request.headers.get('Origin');
  if (origin !== null && origin !== new URL(request.url).origin) return refuse(403, 'cross-site', 'This address only answers the Try now section of this site.');
  const type = request.headers.get('Content-Type') ?? '';
  if (!/^application\/json(;|$)/i.test(type)) return refuse(415, 'content-type', 'Send JSON.');
  return fetchMetadataRefusal(request, EXPECT.api);
}

/** The visitor's address, for rate limiting. Cloudflare always sets it; its absence is a fault. */
export function clientIp(request: Request): string {
  const ip = request.headers.get('CF-Connecting-IP');
  if (ip === null || ip === '') throw new Error('CF-Connecting-IP is missing');
  return ip;
}

/** Reads a JSON body of at most `maxBytes`; undefined when it is too large or not JSON. */
export async function readJson(request: Request, maxBytes: number): Promise<unknown> {
  const text = await request.text();
  if (text.length > maxBytes) return undefined;
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return undefined;
  }
}

export function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}

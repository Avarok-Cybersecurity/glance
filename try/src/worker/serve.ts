// GET routes that serve a stored snapshot: the frame document, its images and the thumbnail.
// Each checks the scan token and the browser's fetch metadata first.
import { TRY } from '../core/config.js';
import type { FrameMode } from '../core/types.js';
import { EXPECT, bytes, fetchMetadataRefusal, html, refuse } from './http.js';
import { keys, type Store } from './snapshot.js';
import { ID_PATTERN, type Tokens } from './token.js';

export interface ServeDeps {
  store: Store;
  tokens: Tokens;
  nowSeconds: number;
}

const GONE = 'This scan has expired. Scan the page again.';

async function authorised(url: URL, id: string, deps: ServeDeps): Promise<boolean> {
  const token = url.searchParams.get('t');
  return ID_PATTERN.test(id) && token !== null && deps.tokens.verify('scan', id, token, deps.nowSeconds, []);
}

function nonce(): string {
  return btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(18))));
}

const isMode = (v: string | null): v is FrameMode => v === 'scan' || v === 'compare';

/** The policy of a snapshot frame: no script but the ones this Worker adds (for `compare`, also the
 *  engine scripts its runner inserts, hence 'strict-dynamic'), nothing loaded from elsewhere. */
export function frameCsp(n: string, mode: FrameMode): string {
  return [
    "default-src 'none'",
    `script-src 'nonce-${n}'${mode === 'compare' ? " 'strict-dynamic'" : ''} 'wasm-unsafe-eval'`,
    // The page's own styles, inlined; styles run no code, and the frame can load nothing they name.
    "style-src 'unsafe-inline' data:",
    // 'self' is the frame's URL origin (this site), although the sandbox makes the document's origin opaque.
    "img-src 'self' data:",
    'font-src data:',
    "base-uri 'none'",
    "form-action 'none'",
    "frame-src 'none'",
    "frame-ancestors 'self'",
    'sandbox allow-scripts',
  ].join('; ');
}

export async function serveFrame(request: Request, id: string, deps: ServeDeps): Promise<Response> {
  const bad = fetchMetadataRefusal(request, EXPECT.frame);
  if (bad !== undefined) return bad;
  const url = new URL(request.url);
  const mode = url.searchParams.get('mode');
  if (!isMode(mode)) return refuse(400, 'mode', 'A frame is served with mode=scan or mode=compare.');
  if (!(await authorised(url, id, deps))) return refuse(403, 'token', GONE);
  const doc = await deps.store.match(keys.document(id));
  if (doc === undefined) return refuse(410, 'expired', GONE);
  const n = nonce();
  // Paths, not URLs: they resolve against the frame's own address, which is this site's.
  const scripts = TRY.frameScripts[mode].map((src) => `<script nonce="${n}" src="${src}"></script>`).join('');
  const withRunner = new HTMLRewriter().onDocument({ end: (end) => void end.append(scripts, { html: true }) }).transform(doc);
  return html(withRunner.body ?? '', frameCsp(n, mode), 0);
}

export async function serveImage(request: Request, id: string, n: string, deps: ServeDeps): Promise<Response> {
  const bad = fetchMetadataRefusal(request, EXPECT.asset);
  if (bad !== undefined) return bad;
  if (!/^\d{1,5}$/.test(n) || !(await authorised(new URL(request.url), id, deps))) return refuse(403, 'token', GONE);
  const res = await deps.store.match(keys.image(id, Number(n)));
  if (res === undefined) return refuse(410, 'expired', GONE);
  const type = res.headers.get('Content-Type');
  if (type === null) throw new Error('a stored snapshot image has no content type');
  return bytes(await res.arrayBuffer(), type, TRY.snapshot.ttlSeconds, false);
}

export async function serveThumbnail(request: Request, id: string, deps: ServeDeps): Promise<Response> {
  const bad = fetchMetadataRefusal(request, EXPECT.thumbnail);
  if (bad !== undefined) return bad;
  if (!(await authorised(new URL(request.url), id, deps))) return refuse(403, 'token', GONE);
  const res = await deps.store.match(keys.thumbnail(id));
  if (res === undefined) return refuse(410, 'expired', GONE);
  return bytes(await res.arrayBuffer(), 'image/webp', TRY.snapshot.ttlSeconds, true);
}

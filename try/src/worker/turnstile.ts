// Turnstile: the widget page this Worker serves into a frame of the Try now section, and the
// server-side siteverify a crawl needs before it starts. The widget page is its own document with
// its own policy, so the site's pages admit no third-party script.
import { TRY } from '../core/config.js';
import { isRecord } from './http.js';

export interface Verification {
  success: boolean;
  hostname: string | null;
  codes: string[];
}

export async function siteverify(fetchFn: typeof fetch, secret: string, token: string, ip: string): Promise<Verification> {
  const form = new FormData();
  form.append('secret', secret);
  form.append('response', token);
  form.append('remoteip', ip);
  const res = await fetchFn(TRY.endpoints.siteverify, { method: 'POST', body: form, signal: AbortSignal.timeout(TRY.fetch.timeoutMs) });
  if (!res.ok) throw new Error(`siteverify answered HTTP ${res.status}`);
  const body: unknown = await res.json();
  if (!isRecord(body) || typeof body.success !== 'boolean') throw new Error('siteverify gave no verdict');
  const codes = Array.isArray(body['error-codes']) ? body['error-codes'].filter((c): c is string => typeof c === 'string') : [];
  return { success: body.success, hostname: typeof body.hostname === 'string' ? body.hostname : null, codes };
}

const ESC: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const esc = (s: string): string => s.replace(/[&<>"']/g, (c) => ESC[c] ?? c);

export function challengeCsp(nonce: string): string {
  return [
    "default-src 'none'",
    `script-src 'nonce-${nonce}' https://challenges.cloudflare.com`,
    `style-src 'nonce-${nonce}'`,
    'frame-src https://challenges.cloudflare.com',
    'connect-src https://challenges.cloudflare.com',
    "base-uri 'none'",
    "form-action 'none'",
    "frame-ancestors 'self'",
  ].join('; ');
}

/** The widget page. On success it posts the token to the Try now section, and only to this site's
 *  origin (its own: frame-ancestors 'self' allows no other parent). */
export function challengePage(siteKey: string, nonce: string): string {
  const config = JSON.stringify({ siteKey }).replace(/</g, '\\u003c');
  return `<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Bot check for crawling</title>
<style nonce="${esc(nonce)}">html,body{margin:0;background:transparent;color-scheme:light dark}main{display:flex;justify-content:flex-start}</style>
</head><body><main><div id="widget"></div></main>
<script nonce="${esc(nonce)}">
const cfg = { ...${config}, origin: location.origin };
window.onTurnstileLoad = () => {
  turnstile.render('#widget', {
    sitekey: cfg.siteKey,
    action: 'crawl',
    theme: 'auto',
    callback: (token) => parent.postMessage({ type: 'glance-try-turnstile', token }, cfg.origin),
    'expired-callback': () => parent.postMessage({ type: 'glance-try-turnstile', token: null }, cfg.origin),
    'error-callback': () => parent.postMessage({ type: 'glance-try-turnstile', token: null, failed: true }, cfg.origin),
  });
};
</script>
<script nonce="${esc(nonce)}" src="${esc(TRY.endpoints.turnstileScript)}&onload=onTurnstileLoad" async defer></script>
</body></html>`;
}

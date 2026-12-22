// Short-lived HMAC tokens. A scan token lets the page fetch one snapshot's frame, images and
// thumbnail; a crawl token lets it render pages of one origin up to one page cap. Each signs
// its kind, id, expiry and bound fields, so a proxied path cannot be reused for another scan,
// another origin, a larger cap or after it expires. The key is a Worker secret (env.ts).

export type TokenKind = 'scan' | 'crawl';

export interface Tokens {
  sign(kind: TokenKind, id: string, expires: number, bound: readonly string[]): Promise<string>;
  verify(kind: TokenKind, id: string, token: string, nowSeconds: number, bound: readonly string[]): Promise<boolean>;
}

const encoder = new TextEncoder();

function b64url(bytes: ArrayBuffer): string {
  let s = '';
  for (const b of new Uint8Array(bytes)) s += String.fromCharCode(b);
  return btoa(s).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
}

function fromB64url(text: string): Uint8Array<ArrayBuffer> | undefined {
  if (!/^[A-Za-z0-9_-]+$/.test(text)) return undefined;
  const bin = atob(text.replaceAll('-', '+').replaceAll('_', '/'));
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

// Fields are joined with a separator none of them may contain, so two field lists never sign the same bytes.
const SEP = '\n';
function message(kind: TokenKind, id: string, expires: number, bound: readonly string[]): Uint8Array<ArrayBuffer> {
  for (const f of [id, ...bound]) if (f.includes(SEP)) throw new Error('token field contains a newline');
  return encoder.encode([kind, id, String(expires), ...bound].join(SEP));
}

export async function hmacTokens(key: Uint8Array<ArrayBuffer>): Promise<Tokens> {
  const k = await crypto.subtle.importKey('raw', key, { name: 'HMAC', hash: 'SHA-256' }, false, ['sign', 'verify']);
  return {
    async sign(kind, id, expires, bound) {
      const mac = await crypto.subtle.sign('HMAC', k, message(kind, id, expires, bound));
      return `${expires}.${b64url(mac)}`;
    },
    async verify(kind, id, token, nowSeconds, bound) {
      const m = /^(\d{1,12})\.([A-Za-z0-9_-]{43})$/.exec(token);
      if (m === null) return false;
      const expires = Number(m[1]);
      if (!(expires > nowSeconds)) return false;
      const mac = fromB64url(m[2] ?? '');
      // One spelling per MAC: the last character's two spare bits must be zero.
      if (mac === undefined || b64url(mac.buffer) !== m[2]) return false;
      // subtle.verify compares in constant time.
      return crypto.subtle.verify('HMAC', k, mac, message(kind, id, expires, bound));
    },
  };
}

/** A random identifier for a scan or a crawl: 128 bits, hex. */
export function randomId(): string {
  const b = crypto.getRandomValues(new Uint8Array(16));
  return Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
}

export const ID_PATTERN = /^[0-9a-f]{32}$/;

// Test harness: the production Worker (wrangler.jsonc, try/src/worker/index.ts, the built site in
// site/dist) run locally by wrangler's unstable_startWorker, with every outbound fetch of the
// Worker answered here (Miniflare's outbound service): DNS over HTTPS answers for the fixture
// hosts, the fixture sites' files, and nothing else. The cloud browser binding is wrangler's
// local Chrome; it never reaches the network itself, because the Worker answers each of its
// requests through the guarded fetcher, whose fetches land here. Turnstile's siteverify is the
// one call passed through to the real service, with Cloudflare's documented test keys.
import { readFileSync, existsSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, extname, join, resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '../../..');
const require = createRequire(join(ROOT, 'try/package.json'));
const { unstable_startWorker: startWorker } = require('wrangler');

/** Cloudflare's documented Turnstile test keys (always pass); test configuration only. */
export const TURNSTILE_TEST = { siteKey: '1x00000000000000000000AA', secretKey: '1x0000000000000000000000000000000AA', hostname: 'example.com' };

const TYPES = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.txt': 'text/plain' };
// The fixture font is the site's own self-hosted Inter (OFL), read from its package, not copied.
const FONT = join(ROOT, 'site/node_modules/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2');

/** DNS: fixture hosts resolve to public addresses; internal.* to a private one; anything else does not exist. */
export const DNS = {
  'shop.example': ['93.184.215.34'],
  'elsewhere.example': ['93.184.215.35'],
  'internal.shop.example': ['10.0.0.5'],
  'rebind.example': ['93.184.215.36', '192.168.1.10'],
};

function dnsAnswer(url) {
  const name = url.searchParams.get('name') ?? '';
  const type = url.searchParams.get('type');
  const addresses = DNS[name];
  if (addresses === undefined) return Response.json({ Status: 3, Answer: [] });
  const want = type === 'AAAA' ? addresses.filter((a) => a.includes(':')) : addresses.filter((a) => !a.includes(':'));
  return Response.json({ Status: 0, Answer: want.map((data) => ({ name, type: type === 'AAAA' ? 28 : 1, TTL: 60, data })) });
}

/** A fixture site's file for a path, or undefined: what the outbound handler (and a live page in a test) serves. */
export function fixtureFile(dir, pathname) {
  if (pathname === '/fonts/fixture.woff2') return { body: readFileSync(FONT), type: TYPES['.woff2'] };
  let file = resolve(dir, `.${decodeURIComponent(pathname)}`);
  if (!file.startsWith(dir)) return undefined;
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html');
  if (!existsSync(file)) return undefined;
  return { body: readFileSync(file), type: TYPES[extname(file)] ?? 'application/octet-stream' };
}

/** The fixture sites: host → directory, plus redirects: "host/path" → Location. */
export const SITES = { 'shop.example': join(import.meta.dirname, 'fixtures/shop') };
export const REDIRECTS = {
  'shop.example/old': 'https://shop.example/about.html',
  'shop.example/to-private': 'http://internal.shop.example/',
  'shop.example/to-metadata': 'http://169.254.169.254/latest/meta-data/',
  'shop.example/loop': 'https://shop.example/loop',
};

/** `slowPaths`: fixture paths answered only after `slowMs`, so a test can see a run in progress.
 *  `persist`: false, or a directory the bindings' data (Durable Objects, cache) is kept in, so a
 *  second instance can start on the first one's data. */
export async function startTryNow({ turnstile, monthlySeconds, slowPaths, slowMs, persist }) {
  const outbound = [];
  const handle = async (request) => {
    const url = new URL(request.url);
    outbound.push(`${request.method} ${url.href}`);
    if (url.hostname === 'cloudflare-dns.com') return dnsAnswer(url);
    // Siteverify goes to Cloudflare for real, with the test secret. The body is read and re-sent:
    // forwarding the intercepted request's stream as is reached siteverify malformed (HTTP 500).
    if (url.href === 'https://challenges.cloudflare.com/turnstile/v0/siteverify') {
      return fetch(url, { method: 'POST', headers: { 'Content-Type': request.headers.get('content-type') }, body: await request.arrayBuffer() });
    }
    const redirect = REDIRECTS[`${url.hostname}${url.pathname}`];
    if (redirect !== undefined) return new Response(null, { status: 302, headers: { Location: redirect } });
    if (slowPaths.includes(url.pathname)) await new Promise((r) => setTimeout(r, slowMs));
    const dir = SITES[url.hostname];
    const file = dir === undefined ? undefined : fixtureFile(dir, url.pathname);
    if (file === undefined) return new Response('not found', { status: 404, headers: { 'Content-Type': 'text/plain' } });
    return new Response(file.body, { headers: { 'Content-Type': file.type, 'Set-Cookie': 'tracking=1' } });
  };
  const bindings = {
    TOKEN_KEY: { type: 'secret_text', value: 'ab'.repeat(32) },
    BROWSER_SECONDS_MONTHLY_LIMIT: { type: 'plain_text', value: String(monthlySeconds) },
    TURNSTILE_HOSTNAME: { type: 'plain_text', value: TURNSTILE_TEST.hostname },
    ...(turnstile ? {
      TURNSTILE_SITE_KEY: { type: 'secret_text', value: TURNSTILE_TEST.siteKey },
      TURNSTILE_SECRET_KEY: { type: 'secret_text', value: TURNSTILE_TEST.secretKey },
    } : {}),
  };
  const worker = await startWorker({
    config: join(ROOT, 'wrangler.jsonc'),
    bindings,
    dev: { outboundService: handle, server: { hostname: '127.0.0.1', port: 0 }, inspector: false, persist, watch: false, logLevel: 'warn' },
  });
  await worker.ready;
  const origin = (await worker.url).origin;
  return { origin, outbound, dispose: () => worker.dispose() };
}

let lastIp = 0;
/** Calls to the Worker as this site's page makes them, each client from its own address, so the
 *  per-address rate limit of one test never touches another. */
export function client(tn) {
  const IP = { 'CF-Connecting-IP': `198.51.100.${++lastIp}` };
  const JSON_POST = { 'Content-Type': 'application/json', 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'empty', ...IP };
  return {
    render: (url, crawl = null, headers = {}) => fetch(`${tn.origin}/try/api/render`, { method: 'POST', headers: { ...JSON_POST, ...headers }, body: JSON.stringify({ url, crawl }) }),
    crawl: (url, pages, turnstile = 'XXXX.DUMMY.TOKEN.XXXX') => fetch(`${tn.origin}/try/api/crawl`, { method: 'POST', headers: JSON_POST, body: JSON.stringify({ url, pages, turnstile }) }),
    get: (path, headers = {}) => fetch(`${tn.origin}${path}`, { headers: { ...IP, ...headers } }),
  };
}

export { ROOT, dirname };

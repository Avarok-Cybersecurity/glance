// The Worker's guards over HTTP, on the production Worker (harness.mjs): what it refuses to render,
// what the snapshot it serves contains and how it is served, the crawl's server-side cap, and the
// two fail-closed states (no Turnstile keys; the monthly browser budget used up).
//   node site/build.mjs && node --test try/test/e2e/api.test.mjs
import assert from 'node:assert/strict';
import { after, before, beforeEach, describe, test } from 'node:test';
import { startTryNow } from './harness.mjs';

// Each test calls from its own address, so the per-address rate limit of one test never touches another.
let lastIp = 0;
function api(tn) {
  const IP = { 'CF-Connecting-IP': `198.51.100.${++lastIp}` };
  const JSON_POST = { 'Content-Type': 'application/json', 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'empty', ...IP };
  return {
    render: (url, crawl = null, headers = {}) => fetch(`${tn.origin}/try/api/render`, { method: 'POST', headers: { ...JSON_POST, ...headers }, body: JSON.stringify({ url, crawl }) }),
    crawl: (url, pages, turnstile = 'XXXX.DUMMY.TOKEN.XXXX') => fetch(`${tn.origin}/try/api/crawl`, { method: 'POST', headers: JSON_POST, body: JSON.stringify({ url, pages, turnstile }) }),
    get: (path, headers = {}) => fetch(`${tn.origin}${path}`, { headers: { ...IP, ...headers } }),
  };
}

describe('with Turnstile configured and budget to spare', () => {
  let tn;
  let a;
  before(async () => {
    tn = await startTryNow({ turnstile: true, monthlySeconds: 36_000 });
  });
  beforeEach(() => {
    a = api(tn);
  });
  after(async () => tn?.dispose());

  test('refuses private, local, metadata and malformed targets before fetching them', async () => {
    const targets = [
      'http://127.0.0.1/', 'http://10.0.0.1/', 'http://169.254.169.254/latest/meta-data/', 'http://[::1]/', 'http://[fd00:ec2::254]/',
      'http://2130706433/', 'http://0x7f000001/', 'http://metadata.google.internal/', 'http://localhost/', 'https://internal.shop.example/',
      'https://rebind.example/', 'https://shop.example:8443/', 'ftp://shop.example/', 'file:///etc/passwd', 'javascript:alert(1)', 'https://user:pw@shop.example/',
    ];
    const before = tn.outbound.filter((u) => !u.includes('cloudflare-dns.com')).length;
    for (const url of targets) {
      const res = await a.render(url);
      assert.equal(res.status, 422, url);
      assert.match((await res.json()).message, /cannot be scanned/, url);
    }
    assert.equal(tn.outbound.filter((u) => !u.includes('cloudflare-dns.com')).length, before, 'no target was fetched');
  });

  test('refuses redirects to private or metadata addresses, and redirect loops', async () => {
    for (const path of ['to-private', 'to-metadata', 'loop']) {
      const res = await a.render(`https://shop.example/${path}`);
      assert.equal(res.status, 422, path);
      assert.match((await res.json()).message, /could not be scanned/, path);
    }
    assert.ok(!tn.outbound.some((u) => u.includes('internal.shop.example/') || u.includes('169.254.169.254')));
  });

  test('serves an inert snapshot, under a token, with no cookie and no CORS', async () => {
    const res = await a.render('https://shop.example/');
    assert.equal(res.status, 200);
    assert.equal(res.headers.get('access-control-allow-origin'), null);
    const page = await res.json();
    assert.equal(page.title, 'Fixture Shop');
    assert.ok(page.links.includes('https://shop.example/about.html'));
    assert.ok(!page.links.some((l) => l.includes('elsewhere.example') || l.endsWith('.pdf')));
    const frame = await a.get(page.frame, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' });
    assert.equal(frame.status, 200);
    const csp = frame.headers.get('content-security-policy');
    assert.match(csp, /default-src 'none'; script-src 'nonce-[^']+' 'wasm-unsafe-eval';/);
    assert.match(csp, /frame-ancestors 'self'/);
    assert.match(csp, /sandbox allow-scripts/);
    for (const h of ['set-cookie', 'access-control-allow-origin']) assert.equal(frame.headers.get(h), null, h);
    const html = await frame.text();
    const scripts = html.match(/<script\b[^>]*>/g) ?? [];
    assert.equal(scripts.length, 2, 'only the engine and the runner');
    assert.ok(scripts.every((s) => /nonce="/.test(s)));
    assert.doesNotMatch(html, /innerHTML|\son[a-z]+=|javascript:|<link\b/i);
    assert.match(html, /<style>/);
    assert.match(html, /\/try\/api\/asset\/[0-9a-f]{32}\/\d+\?t=/);
    // base.css arrives @imported by style.css: inlined as a data: stylesheet, carrying the font as a data: URL.
    const imported = /@import url\("data:text\/css;base64,([A-Za-z0-9+/=]+)"\)/.exec(html);
    assert.ok(imported, 'the @imported sheet is inlined');
    assert.match(Buffer.from(imported[1], 'base64').toString(), /src: url\("data:font\/woff2;base64,/);
    const thumb = await a.get(page.thumbnail, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'image' });
    assert.equal(thumb.status, 200);
    assert.equal(thumb.headers.get('content-type'), 'image/webp');
    assert.equal(thumb.headers.get('set-cookie'), null);
  });

  test('a snapshot path is useless without its token, with another token, or from another site', async () => {
    const page = await (await a.render('https://shop.example/about.html')).json();
    const other = await (await a.render('https://shop.example/contact.html')).json();
    const [path, token] = page.frame.split('?t=');
    const otherToken = other.frame.split('?t=')[1];
    const dest = { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' };
    assert.equal((await a.get(path, dest)).status, 403);
    assert.equal((await a.get(`${path}?t=${otherToken}`, dest)).status, 403);
    assert.equal((await a.get(`${path}?t=${token.slice(0, -2)}AA`, dest)).status, 403);
    assert.equal((await a.get(page.frame, { 'Sec-Fetch-Site': 'cross-site', 'Sec-Fetch-Dest': 'iframe' })).status, 403);
    assert.equal((await a.get(page.frame, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'document' })).status, 403);
    assert.equal((await a.render('https://shop.example/', null, { 'Sec-Fetch-Site': 'cross-site' })).status, 403);
    assert.equal((await a.render('https://shop.example/', null, { Origin: 'https://evil.example' })).status, 403);
  });

  test('a crawl is capped on the server, keeps to its origin and honours robots.txt', async () => {
    assert.equal((await a.crawl('https://shop.example/', 101)).status, 400);
    assert.equal((await a.crawl('https://shop.example/', 0)).status, 400);
    assert.equal((await a.crawl('https://shop.example/private/admin.html', 5)).status, 403);
    // Three crawls a minute per address, refused ones included: the next comes from another address.
    assert.equal((await a.crawl('https://shop.example/', 2)).status, 429);
    a = api(tn);
    const res = await a.crawl('https://shop.example/', 2);
    assert.equal(res.status, 200);
    const crawl = await res.json();
    assert.deepEqual(crawl.rules, { allow: [], disallow: ['/private/'] });
    assert.ok(tn.outbound.includes('GET https://shop.example/robots.txt'));
    assert.equal((await a.render('https://shop.example/private/admin.html', crawl.ticket)).status, 409);
    assert.equal((await a.render('https://elsewhere.example/', crawl.ticket)).status, 409);
    assert.equal((await a.render('https://shop.example/', crawl.ticket)).status, 200);
    assert.equal((await a.render('https://shop.example/about.html', crawl.ticket)).status, 200);
    const third = await a.render('https://shop.example/team.html', crawl.ticket);
    assert.equal(third.status, 409);
    assert.match((await third.json()).message, /limit of 2 pages/);
    // The MAC's first character: every bit of it counts (the last one carries two spare bits).
    const forged = { ...crawl.ticket, token: crawl.ticket.token.replace(/\.(.)/, (_, c) => `.${c === 'A' ? 'B' : 'A'}`) };
    assert.equal((await a.render('https://shop.example/', forged)).status, 403);
  });
});

describe('fail closed', () => {
  let tn;
  let a;
  before(async () => {
    tn = await startTryNow({ turnstile: false, monthlySeconds: 1 });
  });
  beforeEach(() => {
    a = api(tn);
  });
  after(async () => tn?.dispose());

  test('without Turnstile keys the crawl is refused with a message, and the page says so', async () => {
    const res = await a.crawl('https://shop.example/', 5);
    assert.equal(res.status, 503);
    assert.match((await res.json()).message, /Crawling is not available yet/);
    const config = await (await a.get('/try/api/config', { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'empty' })).json();
    assert.equal(config.crawl.available, false);
    assert.equal((await a.get('/try/api/challenge', { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' })).status, 503);
  });

  test('once the monthly browser budget is used, no new browser is started', async () => {
    assert.equal((await a.render('https://shop.example/')).status, 200, 'a single page still works without Turnstile');
    const res = await a.render('https://shop.example/about.html');
    assert.equal(res.status, 503);
    assert.match((await res.json()).message, /used its cloud-browser time for this month/);
  });

  test('rate limits renders per address', async () => {
    const statuses = [];
    for (let i = 0; i < 45; i++) statuses.push((await a.render('https://shop.example/')).status);
    assert.ok(statuses.includes(429), `statuses: ${[...new Set(statuses)].join(', ')}`);
    const after429 = await a.render('https://shop.example/');
    assert.equal(after429.status, 429);
    assert.equal(after429.headers.get('retry-after'), '60');
  });
});

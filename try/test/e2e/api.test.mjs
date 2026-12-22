// The Worker's guards over HTTP, on the production Worker (harness.mjs): what it refuses to render,
// what the snapshot it serves contains and how it is served (as a scan frame and as the live
// comparison's frame), the crawl's server-side cap, the fail-closed state without Turnstile keys,
// and the free limit (the monthly browser budget used up).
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
    tn = await startTryNow({ turnstile: true, monthlySeconds: 36_000, slowPaths: [], slowMs: 0 });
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
    assert.deepEqual(scripts.map((s) => /src="([^"]+)"/.exec(s)[1]), ['/demo/glance.min.js', '/try/runner.js'], 'only the engine and the runner');
    assert.ok(scripts.every((s) => /nonce="/.test(s)));
    assert.doesNotMatch(html, /innerHTML|\son[a-z]+=|javascript:|<link\b/i);
    assert.match(html, /<style>/);
    assert.match(html, /\/try\/api\/asset\/[0-9a-f]{32}\/\d+\?t=/);
    // base.css arrives @imported by style.css: inlined as a data: stylesheet, carrying the font as a data: URL.
    const imported = /@import url\("data:text\/css;base64,([A-Za-z0-9+/=]+)"\)/.exec(html);
    assert.ok(imported, 'the @imported sheet is inlined');
    assert.match(Buffer.from(imported[1], 'base64').toString(), /src: url\("data:font\/woff2;base64,/);
    // The live comparison's frame of the same snapshot: its one script loads each engine itself.
    const compareUrl = page.frame.replace('mode=scan', 'mode=compare');
    const compare = await a.get(compareUrl, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' });
    assert.equal(compare.status, 200);
    assert.match(compare.headers.get('content-security-policy'), /script-src 'nonce-[^']+' 'strict-dynamic' 'wasm-unsafe-eval';.*sandbox allow-scripts/);
    assert.deepEqual(((await compare.text()).match(/<script\b[^>]*>/g) ?? []).map((s) => /src="([^"]+)"/.exec(s)[1]), ['/try/compare-frame.js']);
    const noMode = await a.get(page.frame.replace('&mode=scan', ''), { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' });
    assert.equal(noMode.status, 400);
    const thumb = await a.get(page.thumbnail, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'image' });
    assert.equal(thumb.status, 200);
    assert.equal(thumb.headers.get('content-type'), 'image/webp');
    assert.equal(thumb.headers.get('set-cookie'), null);
  });

  test('a snapshot path is useless without its token, with another token, or from another site', async () => {
    const page = await (await a.render('https://shop.example/about.html')).json();
    const other = await (await a.render('https://shop.example/contact.html')).json();
    const frame = new URL(page.frame, tn.origin);
    const token = frame.searchParams.get('t');
    const otherToken = new URL(other.frame, tn.origin).searchParams.get('t');
    const dest = { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'iframe' };
    const withToken = (t) => `${frame.pathname}?mode=scan${t === null ? '' : `&t=${encodeURIComponent(t)}`}`;
    assert.equal((await a.get(withToken(null), dest)).status, 403);
    assert.equal((await a.get(withToken(otherToken), dest)).status, 403);
    assert.equal((await a.get(withToken(`${token.slice(0, -2)}AA`), dest)).status, 403);
    assert.equal((await a.get(withToken(token), dest)).status, 200, 'the same request with its own token is served');
    assert.equal((await a.get(page.frame, { 'Sec-Fetch-Site': 'cross-site', 'Sec-Fetch-Dest': 'iframe' })).status, 403);
    assert.equal((await a.get(page.frame, { 'Sec-Fetch-Site': 'same-origin', 'Sec-Fetch-Dest': 'document' })).status, 403);
    assert.equal((await a.render('https://shop.example/', null, { 'Sec-Fetch-Site': 'cross-site' })).status, 403);
    assert.equal((await a.render('https://shop.example/', null, { Origin: 'https://evil.example' })).status, 403);
  });

  test('a crawl is capped on the server, keeps to its origin and honours robots.txt', async () => {
    assert.equal((await a.crawl('https://shop.example/', 101)).status, 400);
    assert.equal((await a.crawl('https://shop.example/', 0)).status, 400);
    assert.equal((await a.crawl('https://shop.example/private/admin.html', 5)).status, 403);
    // Three crawls a minute per address, refused ones included: refused calls alone reach the limit
    // (within seven, as the limiter's window may turn over once), and the next comes from another address.
    const refused = [];
    while (refused.at(-1) !== 429 && refused.length < 7) refused.push((await a.crawl('https://shop.example/', 0)).status);
    assert.equal(refused.at(-1), 429, `statuses: ${refused.join(', ')}`);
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
    tn = await startTryNow({ turnstile: false, monthlySeconds: 1, slowPaths: [], slowMs: 0 });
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

  test('rate limits renders per address', async () => {
    const statuses = [];
    for (let i = 0; i < 45; i++) statuses.push((await a.render('https://shop.example/')).status);
    assert.ok(statuses.includes(429), `statuses: ${[...new Set(statuses)].join(', ')}`);
    const after429 = await a.render('https://shop.example/');
    assert.equal(after429.status, 429);
    assert.equal(after429.headers.get('retry-after'), '60');
  });
});

describe('the free limit', () => {
  let tn;
  let a;
  before(async () => {
    // One browser second a month: the first render uses it (charged in whole seconds, at least one).
    tn = await startTryNow({ turnstile: true, monthlySeconds: 1, slowPaths: [], slowMs: 0 });
  });
  beforeEach(() => {
    a = api(tn);
  });
  after(async () => tn?.dispose());

  test('once the monthly browser budget is used, the server starts no new browser and says when it resets', async () => {
    assert.equal((await a.render('https://shop.example/')).status, 200);
    const before = tn.outbound.length;
    const res = await a.render('https://shop.example/about.html');
    assert.equal(res.status, 503);
    const body = await res.json();
    assert.equal(body.error, 'free-limit');
    const now = new Date();
    const reset = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() + 1, 1));
    const day = reset.toLocaleDateString('en-GB', { timeZone: 'UTC', day: 'numeric', month: 'long', year: 'numeric' });
    assert.equal(body.message, `Try now's free limit for this month is reached, so no new pages can be scanned for now. It resets on ${day} at 00:00 UTC.`);
    const retry = Number(res.headers.get('retry-after'));
    assert.ok(Math.abs(retry - (reset.getTime() - Date.now()) / 1000) < 120, `Retry-After ${retry} counts down to the reset`);
    // Its address is still checked (DNS), but the page itself is never fetched.
    assert.ok(!tn.outbound.slice(before).some((l) => l.startsWith('GET https://shop.example/')), 'the refused page was never fetched');
  });

  test('a crawl is refused before it starts, before any bot-check or robots.txt call', async () => {
    const before = tn.outbound.length;
    const res = await a.crawl('https://shop.example/', 5);
    assert.equal(res.status, 503);
    assert.equal((await res.json()).error, 'free-limit');
    assert.deepEqual(tn.outbound.slice(before), []);
  });
});

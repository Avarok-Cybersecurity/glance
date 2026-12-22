// POST /try/api/render: renders one page in the cloud browser and stores its snapshot. In order:
// same-origin JSON POST, per-address rate limit, the crawl's admission (when part of a crawl),
// the URL guard with DNS, a browser lease from the monthly budget, the render, the snapshot.
import { TRY } from '../core/config.js';
import { normalizeLink, sameOrigin } from '../core/crawl.js';
import { checkUrl } from '../core/guard.js';
import type { CrawlTicket, RenderResponse } from '../core/types.js';
import type { Ctx } from './context.js';
import { RenderRefused } from './browser.js';
import { periodEnd } from './budget-logic.js';
import { BrowserQuota, freeLimit } from './limit.js';
import { clientIp, isRecord, json, postRefusal, readJson, refuse } from './http.js';
import { paths, storeSnapshot } from './snapshot.js';
import { ID_PATTERN, randomId } from './token.js';


function parseBody(v: unknown): { url: string; crawl: CrawlTicket | null } | undefined {
  if (!isRecord(v) || typeof v.url !== 'string' || v.url.length > TRY.fetch.maxUrlLength) return undefined;
  if (v.crawl === null) return { url: v.url, crawl: null };
  const c = v.crawl;
  if (!isRecord(c) || typeof c.id !== 'string' || !ID_PATTERN.test(c.id) || typeof c.token !== 'string') return undefined;
  return { url: v.url, crawl: { id: c.id, token: c.token } };
}

/** Same-origin links of the rendered page, normalised and without repeats: the crawl's candidates. */
function crawlLinks(links: readonly string[], page: URL): string[] {
  const out = new Set<string>();
  for (const href of links) {
    const u = normalizeLink(href, page);
    if (u !== undefined && sameOrigin(u, page)) out.add(u.href);
  }
  return [...out];
}

export async function renderRoute(request: Request, ctx: Ctx): Promise<Response> {
  const bad = postRefusal(request);
  if (bad !== undefined) return bad;
  if (!(await ctx.limits.scan.limit({ key: clientIp(request) })).success) {
    return refuse(429, 'rate-limited', 'Too many scans from your address in the last minute. Please wait a moment.', 60);
  }
  const body = parseBody(await readJson(request, TRY.maxRequestBytes));
  if (body === undefined) return refuse(400, 'bad-request', 'Send { url, crawl }.');
  const nowS = Math.floor(ctx.nowMs() / 1000);
  if (body.crawl !== null && !(await ctx.tokens.verify('crawl', body.crawl.id, body.crawl.token, nowS, []))) {
    return refuse(403, 'token', 'This crawl has expired. Start a new one.');
  }
  const deps = ctx.fetchDeps();
  const verdict = await checkUrl(body.url, deps.resolver);
  if (!verdict.ok) return refuse(422, 'refused', `This address cannot be scanned: ${verdict.reason}.`);
  if (body.crawl !== null) {
    const admission = await ctx.crawls(body.crawl.id).admit(verdict.url.href, nowS);
    if (!admission.ok) return refuse(admission.error === 'expired' ? 403 : 409, admission.error, admission.message);
  }

  const lease = randomId();
  const begun = await ctx.budget.begin(lease, ctx.settings.monthlySeconds);
  if (!begun.ok && begun.reason === 'budget') return freeLimit(periodEnd(ctx.nowMs()), ctx.nowMs());
  if (!begun.ok) return refuse(503, 'busy', 'Try now is busy right now. Please try again in a minute.', 30);
  const started = ctx.nowMs();
  let rendered;
  try {
    rendered = await ctx.renderer.render(verdict.url, deps);
  } catch (e) {
    if (e instanceof BrowserQuota) return freeLimit(null, ctx.nowMs());
    if (e instanceof RenderRefused) return refuse(422, 'unreachable', `This page could not be scanned: ${e.reason}.`);
    console.error(JSON.stringify({ event: 'try-now-render-error', message: e instanceof Error ? e.message : String(e) }));
    return refuse(502, 'render-failed', 'The cloud browser could not render this page. Please try again.');
  } finally {
    await ctx.budget.end(lease, (ctx.nowMs() - started) / 1000, ctx.settings.monthlySeconds);
  }

  const id = randomId();
  const expires = nowS + TRY.snapshot.ttlSeconds;
  const token = await ctx.tokens.sign('scan', id, expires, []);
  const links = await storeSnapshot(ctx.store, id, token, rendered);
  const page = new URL(rendered.finalUrl);
  const response: RenderResponse = {
    requested: verdict.url.href,
    url: page.href,
    title: rendered.title.trim().slice(0, 300),
    links: crawlLinks(links, page),
    frame: paths.frame(id, token),
    thumbnail: paths.thumbnail(id, token),
    expires,
  };
  return json(response, 200);
}

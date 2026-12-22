// POST /try/api/crawl starts a crawl: Turnstile verified server-side first (no crawl without
// it), the page cap checked against TRY.crawl.maxPages, the start URL guarded, the site's
// robots.txt fetched for TRY.crawl.robotsAgent and honoured, then a ledger (ledger.ts) that
// counts the crawl's pages on the server. GET /try/api/config and GET /try/api/challenge
// tell the page whether crawling is available and serve the Turnstile widget.
import { TRY } from '../core/config.js';
import { parsePageCap } from '../core/crawl.js';
import { checkUrl } from '../core/guard.js';
import { isAllowed, robotsFromStatus, type RobotsRules } from '../core/robots.js';
import type { CrawlResponse, TryConfigResponse } from '../core/types.js';
import type { Ctx } from './context.js';
import { fetchFollowing, type FetchDeps } from './fetcher.js';
import { EXPECT, clientIp, fetchMetadataRefusal, html, isRecord, json, postRefusal, readJson, refuse } from './http.js';
import { periodEnd } from './budget-logic.js';
import { freeLimit } from './limit.js';
import { randomId } from './token.js';
import { challengeCsp, challengePage, siteverify } from './turnstile.js';

const UNAVAILABLE = 'Crawling is not available yet: the bot check it needs is not set up on this site. Scanning a single page works.';

async function robotsFor(origin: string, deps: FetchDeps): Promise<{ rules: RobotsRules; sentence: string }> {
  const { result } = await fetchFollowing(`${origin}/robots.txt`, 'robots', deps);
  if (result.type !== 'ok') {
    return { rules: robotsFromStatus(0, null, TRY.crawl.robotsAgent), sentence: 'robots.txt could not be read, so the site is treated as closed to crawlers (RFC 9309).' };
  }
  const text = new TextDecoder().decode(result.body);
  const rules = robotsFromStatus(result.status, text, TRY.crawl.robotsAgent);
  const sentence = result.status >= 400 && result.status < 500
    ? `The site has no robots.txt (HTTP ${result.status}), so every page may be crawled.`
    : `The site's robots.txt is honoured for ${TRY.crawl.robotsAgent}: ${rules.disallow.length} disallow and ${rules.allow.length} allow rule${rules.allow.length === 1 ? '' : 's'} apply.`;
  return { rules, sentence };
}

function parseBody(v: unknown): { url: string; pages: unknown; turnstile: string } | undefined {
  if (!isRecord(v) || typeof v.url !== 'string' || v.url.length > TRY.fetch.maxUrlLength) return undefined;
  if (typeof v.turnstile !== 'string' || v.turnstile.length === 0 || v.turnstile.length > 4096) return undefined;
  return { url: v.url, pages: v.pages, turnstile: v.turnstile };
}

export async function crawlRoute(request: Request, ctx: Ctx): Promise<Response> {
  const bad = postRefusal(request);
  if (bad !== undefined) return bad;
  const ip = clientIp(request);
  if (!(await ctx.limits.crawl.limit({ key: ip })).success) {
    return refuse(429, 'rate-limited', 'Too many crawls from your address in the last minute. Please wait a moment.', 60);
  }
  if (!ctx.turnstile.ok) return refuse(503, 'crawl-unavailable', UNAVAILABLE);
  if (!(await ctx.budget.withinBudget(ctx.settings.monthlySeconds))) return freeLimit(periodEnd(ctx.nowMs()), ctx.nowMs());
  const body = parseBody(await readJson(request, TRY.maxRequestBytes));
  if (body === undefined) return refuse(400, 'bad-request', 'Send { url, pages, turnstile }.');
  let pages: number;
  try {
    pages = parsePageCap(body.pages);
  } catch (e) {
    return refuse(400, 'pages', e instanceof Error ? e.message : String(e));
  }
  const check = await siteverify(ctx.fetch, ctx.turnstile.value.secretKey, body.turnstile, ip);
  if (!check.success || check.hostname !== ctx.settings.turnstileHostname) {
    return refuse(403, 'bot-check', 'The bot check did not pass. Please complete it again.');
  }
  const deps = ctx.fetchDeps();
  const verdict = await checkUrl(body.url, deps.resolver);
  if (!verdict.ok) return refuse(422, 'refused', `This address cannot be scanned: ${verdict.reason}.`);
  const origin = verdict.url.origin;
  const robots = await robotsFor(origin, deps);
  if (!isAllowed(robots.rules, `${verdict.url.pathname}${verdict.url.search}`)) {
    return refuse(403, 'robots', `The site's robots.txt asks crawlers (${TRY.crawl.robotsAgent}) not to visit this page, so the crawl does not start. Scanning a single page still works.`);
  }
  const id = randomId();
  const expires = Math.floor(ctx.nowMs() / 1000) + TRY.crawl.tokenSeconds;
  await ctx.crawls(id).init({ origin, cap: pages, taken: 0, expires, robots: robots.rules });
  const response: CrawlResponse = {
    ticket: { id, token: await ctx.tokens.sign('crawl', id, expires, []) },
    origin,
    pages,
    expires,
    robots: robots.sentence,
    rules: robots.rules,
  };
  return json(response, 200);
}

export function configRoute(request: Request, ctx: Ctx): Response {
  const bad = fetchMetadataRefusal(request, EXPECT.api);
  if (bad !== undefined) return bad;
  const body: TryConfigResponse = { crawl: ctx.turnstile.ok ? { available: true } : { available: false, message: UNAVAILABLE } };
  return json(body, 200);
}

export function challengeRoute(request: Request, ctx: Ctx): Response {
  const bad = fetchMetadataRefusal(request, EXPECT.frame);
  if (bad !== undefined) return bad;
  if (!ctx.turnstile.ok) return refuse(503, 'crawl-unavailable', UNAVAILABLE);
  const nonce = btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(18))));
  return html(challengePage(ctx.turnstile.value.siteKey, nonce), challengeCsp(nonce), 0);
}

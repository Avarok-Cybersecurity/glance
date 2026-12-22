// The Worker on glance.avarok.net. wrangler.jsonc runs it first only for /try/api/*; every other
// path is the static site. This module is the only one that reads `env`: it builds the ports
// the routes use (context.ts) and dispatches. Design: docs/design/11-try-now.md.
import { browserRunRenderer } from './browser.js';
import { BrowserBudget, budgetStub } from './budget.js';
import type { Ctx } from './context.js';
import { challengeRoute, configRoute, crawlRoute } from './crawl-route.js';
import { cachingResolver, dohResolver } from './doh.js';
import { parseSettings, parseTokenKey, parseTurnstile, type Env } from './env.js';
import { refuse } from './http.js';
import { CrawlLedger, crawlStub } from './ledger.js';
import { renderRoute } from './render.js';
import { serveFrame, serveImage, serveThumbnail, type ServeDeps } from './serve.js';
import { durableStore, SnapshotStore } from './snapshot-store.js';
import { hmacTokens } from './token.js';

export { BrowserBudget, CrawlLedger, SnapshotStore };

const NOT_CONFIGURED = 'Try now is not configured on this deployment yet. Please try again later.';

async function context(request: Request, env: Env): Promise<Ctx | Response> {
  const settings = parseSettings(env);
  const key = parseTokenKey(env);
  if (!settings.ok || !key.ok) {
    console.error(JSON.stringify({ event: 'try-now-config', problem: settings.ok ? (key.ok ? '' : key.problem) : settings.problem }));
    return refuse(503, 'not-configured', NOT_CONFIGURED);
  }
  const origin = new URL(request.url).origin;
  const fetchFn: typeof fetch = (input, init) => fetch(input, init);
  return {
    origin,
    settings: settings.value,
    tokens: await hmacTokens(key.value),
    turnstile: parseTurnstile(env),
    renderer: browserRunRenderer(env.BROWSER),
    fetchDeps: () => ({ fetch: fetchFn, resolver: cachingResolver(dohResolver(fetchFn)) }),
    fetch: fetchFn,
    store: durableStore(env.SNAPSHOTS, () => Date.now()),
    budget: budgetStub(env),
    crawls: (id) => crawlStub(env, id),
    limits: { scan: env.SCAN_LIMIT, crawl: env.CRAWL_LIMIT },
    nowMs: () => Date.now(),
  };
}

async function route(request: Request, ctx: Ctx): Promise<Response> {
  const { pathname } = new URL(request.url);
  const parts = pathname.split('/').slice(3); // '', 'try', 'api', ...
  const serve: ServeDeps = { store: ctx.store, tokens: ctx.tokens, nowSeconds: Math.floor(ctx.nowMs() / 1000) };
  const get = request.method === 'GET';
  switch (parts[0]) {
    case 'config': if (get && parts.length === 1) return configRoute(request, ctx); break;
    case 'challenge': if (get && parts.length === 1) return challengeRoute(request, ctx); break;
    case 'render': if (parts.length === 1) return renderRoute(request, ctx); break;
    case 'crawl': if (parts.length === 1) return crawlRoute(request, ctx); break;
    case 'frame': if (get && parts.length === 2) return serveFrame(request, parts[1] ?? '', serve); break;
    case 'thumb': if (get && parts.length === 2) return serveThumbnail(request, parts[1] ?? '', serve); break;
    case 'asset': if (get && parts.length === 3) return serveImage(request, parts[1] ?? '', parts[2] ?? '', serve); break;
    default: break;
  }
  return refuse(404, 'not-found', 'No such Try now address.');
}

export default {
  async fetch(request, env) {
    const ctx = await context(request, env);
    return ctx instanceof Response ? ctx : route(request, ctx);
  },
} satisfies ExportedHandler<Env>;

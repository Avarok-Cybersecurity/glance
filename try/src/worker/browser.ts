// The Renderer on Cloudflare Browser Run (the BROWSER binding, @cloudflare/puppeteer). One browser
// per render, closed when it is done. The session's guardrails allow no outbound domain at all:
// every request is paused and answered by intercept.ts through the guarded fetcher, so the
// browser reaches nothing the guard has not checked. Page scripts run here (single-page apps
// render); the snapshot served to the visitor carries none.
import puppeteer, { type Browser, type HTTPRequest, type Page } from '@cloudflare/puppeteer';
import { TRY } from '../core/config.js';
import type { FetchDeps } from './fetcher.js';
import { BrowserQuota, isQuotaRefusal } from './limit.js';
import { answer, newInterceptState, type Captured, type PausedRequest } from './intercept.js';
import { SERIALIZE_DOM, type Serialized } from './serialize.js';

export interface Rendered {
  finalUrl: string;
  baseUrl: string;
  title: string;
  html: string;
  screenshot: Uint8Array;
  captured: Map<string, Captured>;
}

/** The page itself could not be rendered; `reason` is for the visitor. */
export class RenderRefused extends Error {
  constructor(readonly reason: string) {
    super(reason);
  }
}

export interface Renderer {
  render(url: URL, deps: FetchDeps): Promise<Rendered>;
}

function paused(req: HTTPRequest, page: Page): PausedRequest {
  return {
    url: req.url(),
    method: req.method(),
    resourceType: req.resourceType(),
    mainDocument: req.isNavigationRequest() && req.frame() === page.mainFrame(),
    redirects: req.redirectChain().length,
    respond: (r) => req.respond(r),
    abort: () => req.abort('blockedbyclient'),
    proceedLocal: () => req.continue(),
  };
}

function isSerialized(v: unknown): v is Serialized {
  if (typeof v !== 'object' || v === null) return false;
  const o = v as Record<string, unknown>;
  return typeof o.html === 'string' && typeof o.baseUrl === 'string' && typeof o.title === 'string';
}

async function settle(page: Page): Promise<void> {
  try {
    await page.waitForNetworkIdle({ idleTime: 500, timeout: TRY.render.settleMs });
  } catch (e) {
    // A page that keeps loading (polling, analytics) is captured as it is after the settle time.
    if (!(e instanceof Error && e.name === 'TimeoutError')) throw e;
  }
}

async function capture(browser: Browser, url: URL, deps: FetchDeps): Promise<Rendered> {
  const page = await browser.newPage();
  await page.setViewport(TRY.render.viewport);
  await page.setUserAgent(`${await browser.userAgent()} ${TRY.userAgent}`);
  await page.setBypassServiceWorker(true);
  await page.setRequestInterception(true);
  const state = newInterceptState();
  page.on('request', (req) => void answer(paused(req, page), state, deps));
  try {
    await page.goto(url.href, { waitUntil: 'load', timeout: TRY.render.navigationMs });
  } catch (e) {
    if (state.documentRefusal !== undefined) throw new RenderRefused(state.documentRefusal);
    if (e instanceof Error && e.name === 'TimeoutError') throw new RenderRefused('the page did not finish loading in time');
    throw e;
  }
  if (state.documentRefusal !== undefined) throw new RenderRefused(state.documentRefusal);
  await settle(page);
  const dom: unknown = await page.evaluate(SERIALIZE_DOM);
  if (!isSerialized(dom)) throw new Error('the page could not be serialized');
  const { width, height } = TRY.render.viewport;
  const screenshot = await page.screenshot({
    type: 'webp',
    quality: TRY.render.thumbnailQuality,
    clip: { x: 0, y: 0, width, height, scale: TRY.render.thumbnailWidth / width },
  });
  if (state.failures > 0) console.warn(JSON.stringify({ event: 'try-now-render-failures', count: state.failures, first: state.firstFailure }));
  return { finalUrl: page.url(), baseUrl: dom.baseUrl, title: dom.title, html: dom.html, screenshot, captured: state.captured };
}

export function browserRunRenderer(binding: Fetcher): Renderer {
  return {
    async render(url, deps) {
      let browser: Browser;
      try {
        browser = await puppeteer.launch(binding, { guardrails: { allowedDomains: [] } });
      } catch (e) {
        const reason = e instanceof Error ? e.message : String(e);
        if (isQuotaRefusal(reason)) throw new BrowserQuota(reason);
        throw e;
      }
      try {
        return await capture(browser, url, deps);
      } finally {
        await browser.close();
      }
    },
  };
}

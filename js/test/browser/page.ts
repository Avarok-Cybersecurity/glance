// Runs glance in real Chromium pages (layout, frames and postMessage are not faithful in a fake
// DOM). Uses the built bundle, so `npm run build` must have run; nothing here is mocked.
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium, type Browser, type BrowserContext, type Page } from 'playwright';

const BUNDLE = resolve(import.meta.dirname, '../../../dist/glance.min.js');

export interface Harness {
  open(html: string, frames?: Record<string, string>): Promise<Page>;
  close(): Promise<void>;
  source: string;
}

export async function harness(): Promise<Harness> {
  if (!existsSync(BUNDLE)) throw new Error('browser tests need dist/glance.min.js: run `npm run build` first');
  const source = readFileSync(BUNDLE, 'utf8');
  const browser: Browser = await chromium.launch();
  const context: BrowserContext = await browser.newContext({ viewport: { width: 1024, height: 768 } });
  await context.route('**/*', (route) => route.abort());
  return {
    source,
    async open(html: string, frames?: Record<string, string>): Promise<Page> {
      const page = await context.newPage();
      const pages: Record<string, string> = { 'http://main.test/': html, ...frames };
      await page.route('**/*', (route) => {
        const body = pages[route.request().url()];
        return body === undefined ? route.abort() : route.fulfill({ status: 200, contentType: 'text/html', body });
      });
      await page.goto('http://main.test/');
      return page;
    },
    async close(): Promise<void> {
      await browser.close();
    },
  };
}

/** Injects the engine into every frame of the page except those whose URL is in `skip`. */
export async function inject(h: Harness, page: Page, skip: readonly string[] = []): Promise<void> {
  for (const f of page.frames().slice().reverse()) {
    if (f !== page.mainFrame() && skip.includes(f.url())) continue;
    await f.evaluate(h.source);
  }
}

export const doc = (body: string, head = '<title>t</title>'): string =>
  `<!doctype html><html lang="en"><head>${head}</head><body>${body}</body></html>`;

export interface RCheck { id: string; message: string; data: unknown; relatedNodes: { target: string[] }[] }
export interface RNode { target: string[]; impact: string | null; any: RCheck[]; all: RCheck[]; none: RCheck[] }
export interface RRule { id: string; impact: string | null; help: string; error?: { message: string }; nodes: RNode[] }
export interface R { violations: RRule[]; passes: RRule[]; incomplete: RRule[]; inapplicable: RRule[] }

declare global {
  interface Window {
    axe: import('../../src/api/index.js').Axe;
  }
}

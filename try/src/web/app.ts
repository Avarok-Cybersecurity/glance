// The Try now section's controller, loaded by the home page's inline script on the visitor's
// first use of the form (nothing loads before). A page is rendered by the cloud browser (the
// Worker), then checked here: glance runs in a sandboxed frame of this page (frame.ts) and the
// score is computed in this module from its results.
import { TRY, type Impact } from '../core/config.js';
import { CrawlQueue, parsePageCap } from '../core/crawl.js';
import { runCrawl } from '../core/crawl-run.js';
import { checkUrlShape } from '../core/guard.js';
import { isAllowed } from '../core/robots.js';
import { scorePage } from '../core/score.js';
import type { CrawlTicket } from '../core/types.js';
import { api, ApiFailure } from './api.js';
import { byId } from './dom.js';
import { scanInFrame } from './frame.js';
import { ResultsTable } from './table.js';
import { BotCheck } from './botcheck.js';

declare const __TRY_IMPACTS__: Readonly<Record<string, Impact>>;

function impactOf(ruleId: string): Impact {
  const impact = __TRY_IMPACTS__[ruleId];
  if (impact === undefined) throw new Error(`glance reported a rule this page does not know: ${ruleId}`);
  return impact;
}

const message = (e: unknown): string => (e instanceof Error ? e.message : String(e));
const isAbort = (e: unknown): boolean => e instanceof DOMException && e.name === 'AbortError';

/** What the visitor typed, as an absolute http(s) URL; a bare host gets https://. */
export function normalizeInput(raw: string): string {
  const t = raw.trim();
  return /^[a-z][a-z0-9+.-]*:/i.test(t) ? t : `https://${t}`;
}

class TryNow {
  readonly #ui = {
    form: byId('try-form', HTMLFormElement),
    url: byId('try-url', HTMLInputElement),
    urlError: byId('try-url-error', HTMLParagraphElement),
    crawl: byId('try-crawl', HTMLInputElement),
    pages: byId('try-pages', HTMLInputElement),
    crawlNote: byId('try-crawl-note', HTMLParagraphElement),
    start: byId('try-start', HTMLButtonElement),
    cancel: byId('try-cancel', HTMLButtonElement),
    status: byId('try-status', HTMLParagraphElement),
    results: byId('try-results', HTMLElement),
    frames: byId('try-frames', HTMLDivElement),
    skipped: byId('try-skipped', HTMLUListElement),
  };
  readonly #table = new ResultsTable(byId('try-table', HTMLTableElement), byId('try-details', HTMLDivElement), byId('try-summary', HTMLParagraphElement));
  readonly #bot = new BotCheck(byId('try-botcheck', HTMLDivElement), this.#ui.crawlNote);
  #running: AbortController | null = null;

  constructor() {
    this.#ui.cancel.addEventListener('click', () => this.#running?.abort(new DOMException('Cancelled', 'AbortError')));
  }

  async crawlToggled(): Promise<void> {
    const on = this.#ui.crawl.checked;
    this.#ui.pages.disabled = !on;
    if (!on) return this.#bot.unmount();
    try {
      const config = await api.config(AbortSignal.timeout(TRY.fetch.timeoutMs));
      if (!config.crawl.available) {
        this.#ui.crawl.checked = false;
        this.#ui.pages.disabled = true;
        this.#ui.crawlNote.textContent = config.crawl.message;
        return;
      }
      this.#bot.mount();
    } catch (e) {
      this.#ui.crawl.checked = false;
      this.#ui.pages.disabled = true;
      this.#ui.crawlNote.textContent = `Crawling cannot be offered right now: ${message(e)}`;
    }
  }

  private invalid(text: string): void {
    this.#ui.urlError.textContent = text;
    this.#ui.url.setAttribute('aria-invalid', 'true');
    this.#ui.url.focus();
  }

  async start(): Promise<void> {
    if (this.#running !== null) return;
    this.#ui.urlError.textContent = '';
    this.#ui.url.removeAttribute('aria-invalid');
    const shape = checkUrlShape(normalizeInput(this.#ui.url.value));
    if (!shape.ok) return this.invalid(`This address cannot be scanned: ${shape.reason}.`);
    let pages: number | null = null;
    if (this.#ui.crawl.checked) {
      try {
        pages = parsePageCap(this.#ui.pages.value);
      } catch (e) {
        return this.invalid(message(e));
      }
      if (this.#bot.token === null) {
        this.#bot.mount();
        this.#ui.crawlNote.textContent = 'Complete the bot check first; crawling starts after it.';
        return;
      }
    }
    const run = new AbortController();
    this.#running = run;
    this.busy(true);
    this.#table.clear();
    this.#ui.skipped.replaceChildren();
    this.#ui.results.hidden = false;
    try {
      if (pages === null) await this.single(shape.url, run.signal);
      else await this.crawl(shape.url, pages, run.signal);
    } catch (e) {
      this.#ui.status.textContent = isAbort(e) ? 'Cancelled.' : message(e);
    } finally {
      this.#running = null;
      this.busy(false);
    }
  }

  private busy(on: boolean): void {
    this.#ui.start.disabled = on;
    this.#ui.cancel.hidden = !on;
    this.#ui.form.setAttribute('aria-busy', String(on));
  }

  private async scan(url: string, ticket: CrawlTicket | null, signal: AbortSignal): Promise<{ finalUrl: URL; links: readonly string[] }> {
    const page = await api.render(url, ticket, signal);
    const { results, elements } = await scanInFrame(this.#ui.frames, page.frame, `Scan of ${page.url}`, signal);
    this.#table.add({
      order: this.#table.count + 1, url: page.url, title: page.title, thumbnail: page.thumbnail,
      score: scorePage(results, impactOf), violations: results.violations, elements,
    });
    return { finalUrl: new URL(page.url), links: page.links };
  }

  private async single(url: URL, signal: AbortSignal): Promise<void> {
    this.#ui.status.textContent = `Rendering ${url.href} in the cloud browser…`;
    await this.scan(url.href, null, signal);
    this.#ui.status.textContent = 'Scanned 1 page. The results are below.';
  }

  private async crawl(start: URL, pages: number, signal: AbortSignal): Promise<void> {
    this.#ui.status.textContent = 'Starting the crawl…';
    const token = this.#bot.take();
    const crawl = await api.crawl(start.href, pages, token, signal);
    const queue = new CrawlQueue(start, crawl.pages, (u) => isAllowed(crawl.rules, `${u.pathname}${u.search}`));
    const progress = (): void => {
      this.#ui.status.textContent = `${crawl.robots} Scanned ${this.#table.count} of up to ${crawl.pages} pages; ${queue.pending} waiting.`;
    };
    progress();
    const result = await runCrawl({
      queue, concurrency: TRY.crawl.concurrency, signal,
      scan: (u, s) => this.scan(u.href, crawl.ticket, s),
      onPage: (event) => {
        if (!event.ok && !isAbort(event.error)) {
          const reason = event.error instanceof ApiFailure || event.error instanceof Error ? event.error.message : String(event.error);
          const li = document.createElement('li');
          li.textContent = `${event.url.href}: ${reason}`;
          this.#ui.skipped.append(li);
        }
        progress();
      },
    });
    const skippedRobots = queue.skipped.disallowed;
    this.#ui.status.textContent = `${result.cancelled ? 'Cancelled after' : 'Crawl finished:'} ${result.scanned} page${result.scanned === 1 ? '' : 's'} scanned`
      + `${result.failed > 0 ? `, ${result.failed} could not be scanned` : ''}${skippedRobots > 0 ? `, ${skippedRobots} skipped for robots.txt` : ''}.`;
  }
}

let app: TryNow | undefined;

/** Called by the home page's inline script, the form's only listener, with each submit and change. */
export function attach(event: Event): void {
  app ??= new TryNow();
  if (event.type === 'submit') void app.start();
  else if (event.target instanceof HTMLInputElement && event.target.id === 'try-crawl') void app.crawlToggled();
}

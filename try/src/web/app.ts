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
import { FREE_LIMIT, type CrawlTicket } from '../core/types.js';
import { api, ApiFailure } from './api.js';
import { byId, h } from './dom.js';
import { scanInFrame } from './frame.js';
import { Reveal } from './reveal.js';
import { progressOf } from './rows.js';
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
const isFreeLimit = (e: unknown): e is ApiFailure => e instanceof ApiFailure && e.code === FREE_LIMIT;
/** Why a page was not scanned, as the end of "Not scanned: …". */
const why = (e: unknown): string => (isFreeLimit(e) ? 'free limit reached' : isAbort(e) ? 'cancelled' : message(e).replace(/\.$/, ''));
const plural = (n: number, one: string): string => `${n} ${one}${n === 1 ? '' : 's'}`;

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
    progressWrap: byId('try-progress-wrap', HTMLDivElement),
    progress: byId('try-progress', HTMLProgressElement),
    progressText: byId('try-progress-text', HTMLSpanElement),
    results: byId('try-results', HTMLElement),
    outcome: byId('try-outcome', HTMLParagraphElement),
    frames: byId('try-frames', HTMLDivElement),
  };
  readonly #table = new ResultsTable(byId('try-table', HTMLTableElement), byId('try-details', HTMLDivElement), byId('try-summary', HTMLParagraphElement));
  readonly #bot = new BotCheck(byId('try-botcheck', HTMLDivElement), this.#ui.crawlNote);
  readonly #reveal = new Reveal({ form: this.#ui.form, progress: this.#ui.progressWrap, results: this.#ui.results, heading: byId('try-results-h', HTMLHeadingElement) });
  readonly #startLabel = this.#ui.start.textContent;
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
    this.#ui.status.textContent = '';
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
    this.#ui.results.hidden = false;
    this.#ui.outcome.textContent = '';
    this.#reveal.runStarted();
    this.#ui.status.classList.remove('try-limit');
    try {
      if (pages === null) await this.single(shape.url, run.signal);
      else await this.crawl(shape.url, pages, run.signal);
    } catch (e) {
      // The free limit stops the run: the rows still waiting are marked, the finished ones stay.
      this.#table.stopPending(why(e));
      this.#ui.status.textContent = isAbort(e) ? 'Cancelled.' : message(e);
      this.#ui.status.classList.toggle('try-limit', isFreeLimit(e));
      // Said beside the results too: that is where the visitor is taken.
      if (!isAbort(e)) this.#ui.outcome.textContent = message(e);
    } finally {
      this.#running = null;
      this.busy(false);
    }
    // A visitor who pressed Cancel is at the form by choice.
    if (!run.signal.aborted) this.#reveal.runEnded();
  }

  private busy(on: boolean): void {
    this.#ui.start.disabled = on;
    this.#ui.start.replaceChildren(...(on ? [h('span', { class: 'try-spinner', 'aria-hidden': 'true' }), ' Scanning…'] : [this.#startLabel]));
    this.#ui.cancel.hidden = !on;
    this.#ui.form.setAttribute('aria-busy', String(on));
    this.#table.busy(on);
    this.#ui.progressWrap.classList.toggle('try-running', on);
    this.showProgress();
  }

  /** The bar: pages scanned of the pages listed. Not a live region: the status line speaks. */
  private showProgress(): void {
    const p = progressOf(this.#table.rows.all);
    this.#ui.progressWrap.hidden = this.#table.rows.size === 0;
    this.#ui.progress.max = p.max;
    this.#ui.progress.value = p.value;
    this.#ui.progressText.textContent = p.text;
  }

  /** One page: its row goes from waiting to scanning to filled; a failure marks it (and is rethrown). */
  private async scan(url: string, ticket: CrawlTicket | null, signal: AbortSignal): Promise<{ finalUrl: URL; links: readonly string[] }> {
    this.#table.set(url, { kind: 'scanning' }, url);
    try {
      const page = await api.render(url, ticket, signal);
      const { results, elements } = await scanInFrame(this.#ui.frames, page.frame, `Scan of ${page.url}`, signal);
      this.#table.set(url, {
        kind: 'done', title: page.title, thumbnail: page.thumbnail, score: scorePage(results, impactOf), violations: results.violations, elements,
      }, page.url);
      return { finalUrl: new URL(page.url), links: page.links };
    } catch (e) {
      this.#table.set(url, { kind: 'unscanned', reason: why(e) }, url);
      throw e;
    } finally {
      this.showProgress();
    }
  }

  private async single(url: URL, signal: AbortSignal): Promise<void> {
    this.#table.queue(url.href);
    this.showProgress();
    this.#ui.status.textContent = `Rendering ${url.href} in the cloud browser…`;
    await this.scan(url.href, null, signal);
    this.#ui.status.textContent = 'Scanned 1 page. The results are below.';
  }

  private async crawl(start: URL, pages: number, signal: AbortSignal): Promise<void> {
    const first = new URL(start.href);
    first.hash = '';
    this.#table.queue(first.href);
    this.showProgress();
    this.#ui.status.textContent = 'Starting the crawl…';
    const token = this.#bot.take();
    const crawl = await api.crawl(start.href, pages, token, signal);
    const queue = new CrawlQueue(start, crawl.pages, (u) => isAllowed(crawl.rules, `${u.pathname}${u.search}`));
    // Rows appear as pages are queued (as many as the cap still allows), and the status line, a
    // polite live region, speaks once per finished page.
    const listed = (): void => {
      for (const u of queue.upcoming()) this.#table.queue(u.href);
      this.showProgress();
      this.#ui.status.textContent = `${crawl.robots} Scanned ${plural(this.#table.rows.scanned.length, 'page')} of up to ${crawl.pages}; ${queue.upcoming().length} waiting.`;
    };
    listed();
    const result = await runCrawl({
      queue, concurrency: TRY.crawl.concurrency, signal,
      scan: (u, s) => this.scan(u.href, crawl.ticket, s),
      onPage: (event) => {
        // Reaching the free limit ends the crawl: no further page starts (runCrawl rethrows it).
        if (!event.ok && isFreeLimit(event.error)) throw event.error;
        listed();
      },
    });
    if (result.cancelled) this.#table.stopPending('cancelled');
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

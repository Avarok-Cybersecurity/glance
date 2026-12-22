// The Turnstile widget for crawling, in a frame of this site served by the Worker
// (/try/api/challenge), so the home page itself admits no third-party script. The frame posts the
// token; it is accepted only from that frame's window and this site's origin. A token is used once.
const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null;

export class BotCheck {
  #frame: HTMLIFrameElement | null = null;
  #token: string | null = null;

  constructor(private readonly host: HTMLElement, private readonly note: HTMLElement) {
    window.addEventListener('message', (event) => {
      if (this.#frame === null || event.source !== this.#frame.contentWindow || event.origin !== window.location.origin) return;
      const data: unknown = event.data;
      if (!isObject(data) || data.type !== 'glance-try-turnstile') return;
      this.#token = typeof data.token === 'string' ? data.token : null;
      // Once passed, the widget has nothing more to show: it folds away, and comes back if the token expires.
      this.#frame.hidden = this.#token !== null;
      this.note.textContent = this.#token !== null ? 'Bot check passed. You can start the crawl.'
        : data.failed === true ? 'The bot check could not run. Reload the page to try again.' : 'The bot check expired. Complete it again.';
    });
  }

  get token(): string | null {
    return this.#token;
  }

  mount(): void {
    if (this.#frame !== null) return;
    const frame = document.createElement('iframe');
    frame.setAttribute('title', 'Bot check for crawling');
    frame.className = 'try-botframe';
    frame.src = '/try/api/challenge';
    this.host.append(frame);
    this.#frame = frame;
    this.note.textContent = 'Complete the bot check to crawl.';
  }

  unmount(): void {
    this.#frame?.remove();
    this.#frame = null;
    this.#token = null;
    this.note.textContent = '';
  }

  /** The token, consumed: the next crawl needs a fresh check, which mount() loads when it is asked for. */
  take(): string {
    const token = this.#token;
    if (token === null) throw new Error('Complete the bot check first.');
    this.unmount();
    return token;
  }
}

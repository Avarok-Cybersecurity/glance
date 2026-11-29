// The installed messenger of this window, its topic handlers, and request/reply with timeouts.
import { randomUuid } from '../utils/uuid.js';
import { postMessageMessenger, type Messenger, type Responder, type TopicData } from './messenger.js';

export type Topic = (message: unknown, respond: Responder) => void;
export const NO_ANSWER: unique symbol = Symbol('no answer');

export class FrameComms {
  private messenger: Messenger;
  private close: (() => void) | null = null;
  private readonly topics = new Map<string, Topic>();

  constructor(private readonly win: Window, private readonly origins: () => readonly string[]) {
    this.messenger = postMessageMessenger(win, origins);
    this.install(this.messenger);
  }

  /** axe.frameMessenger: replaces the transport; the previous one's close is called. */
  install(m: Messenger): void {
    if (typeof (m as { open?: unknown }).open !== 'function') throw new Error('open callback must be a function');
    if (typeof (m as { post?: unknown }).post !== 'function') throw new Error('post callback must be a function');
    this.close?.();
    const closer = m.open((data: TopicData, respond: Responder) => this.dispatch(data, respond));
    this.close = typeof closer === 'function' ? (closer as () => void) : null;
    this.messenger = m;
  }

  installDefault(): void {
    this.install(postMessageMessenger(this.win, this.origins));
  }

  on(topic: string, handler: Topic): void {
    this.topics.set(topic, handler);
  }

  private dispatch(data: TopicData, respond: Responder): void {
    const handler = this.topics.get(data.topic);
    if (handler !== undefined) handler(data.message, respond);
  }

  /**
   * Sends `message` on `topic` to `frame` and resolves with the first reply, or NO_ANSWER when
   * nothing was sent or nothing came back within `waitMs`. Errors in replies reject.
   */
  request(frame: Window, topic: string, message: unknown, waitMs: number): Promise<unknown> {
    return new Promise((resolve, reject) => {
      let settled = false;
      const timer = setTimeout(() => finish(() => resolve(NO_ANSWER)), waitMs);
      const finish = (f: () => void): void => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        f();
      };
      const data: TopicData = { topic, message, channelId: randomUuid(), keepalive: false };
      let sent: unknown;
      try {
        sent = this.messenger.post(frame, data, (reply) => {
          finish(() => (reply instanceof Error ? reject(reply) : resolve(reply)));
        });
      } catch (e) {
        finish(() => reject(e));
        return;
      }
      if (sent === false) finish(() => resolve(NO_ANSWER));
    });
  }
}

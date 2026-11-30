// Frame messaging (api-frames.md, frameMessenger): the messenger interface, the default one
// over window.postMessage with this window's allowedOrigins, and request/reply with timeouts.
// Payloads are JSON text; errors cross as plain objects and are revived as Errors.

export interface TopicData {
  topic: string;
  message: unknown;
  channelId: string;
  keepalive: boolean;
}
export type Responder = (message: unknown, keepalive?: boolean, replyHandler?: ReplyHandler) => void;
export type ReplyHandler = (message: unknown, keepalive: boolean, responder: Responder) => void;
export type TopicHandler = (data: TopicData, responder: Responder) => void;

export interface Messenger {
  open(topicHandler: TopicHandler): unknown;
  post(frameWindow: Window, data: TopicData, replyHandler: ReplyHandler): unknown;
}

const MARK = 'glance/1';
const SAME = '<same_origin>';
const ALL = '<unsafe_all_origins>';

interface Wire extends TopicData {
  mark: typeof MARK;
  reply: boolean;
}

export function encodeError(e: unknown): unknown {
  if (!(e instanceof Error)) return e;
  return { glanceError: { name: e.name, message: e.message, stack: e.stack ?? '' } };
}

export function decodeError(m: unknown): unknown {
  const g = typeof m === 'object' && m !== null ? (m as { glanceError?: unknown }).glanceError : undefined;
  if (typeof g !== 'object' || g === null) return m;
  const { name, message, stack } = g as { name: string; message: string; stack: string };
  const e = new Error(message);
  e.name = name;
  e.stack = stack;
  return e;
}

export function originAllowed(origins: readonly string[], own: string, origin: string): boolean {
  return origins.includes(ALL) || origins.includes(origin) || (origins.includes(SAME) && origin === own && own !== 'null');
}

/** The default messenger: postMessage, answering and sending only to allowed origins. */
export function postMessageMessenger(win: Window, origins: () => readonly string[]): Messenger {
  const channels = new Map<string, ReplyHandler>();
  const send = (target: Window, data: TopicData, reply: boolean, targetOrigin: string): void => {
    const wire: Wire = { mark: MARK, reply, ...data, message: encodeError(data.message) };
    target.postMessage(JSON.stringify(wire), targetOrigin);
  };
  // The window's origin, not its URL's: an about:blank or srcdoc frame inherits its creator's
  // origin while `location.origin` says 'null'. An opaque origin ('null': a sandboxed frame, a
  // top-level about:blank) is the same origin as nothing, so `<same_origin>` addresses no
  // frame from it (observed in the differential suite).
  const targets = (): string[] => {
    const own = win.origin;
    const list = origins().flatMap((o) => (o === ALL ? ['*'] : o === SAME ? (own === 'null' ? [] : [own]) : [o]));
    return list.includes('*') ? ['*'] : [...new Set(list)];
  };
  return {
    open(topicHandler: TopicHandler): () => void {
      const listener = (ev: MessageEvent): void => {
        if (typeof ev.data !== 'string' || !ev.data.startsWith('{"mark":"glance/1"')) return;
        if (!originAllowed(origins(), win.origin, ev.origin)) return;
        const wire = JSON.parse(ev.data) as Wire;
        const source = ev.source as Window | null;
        if (source === null) return;
        const responder: Responder = (message, keepalive = false, replyHandler) => {
          const channelId = wire.channelId;
          if (replyHandler !== undefined) channels.set(channelId, replyHandler);
          send(source, { topic: wire.topic, message, channelId, keepalive }, true, ev.origin === 'null' ? '*' : ev.origin);
        };
        if (wire.reply) {
          const handler = channels.get(wire.channelId);
          if (handler === undefined) return;
          if (!wire.keepalive) channels.delete(wire.channelId);
          handler(decodeError(wire.message), wire.keepalive, responder);
          return;
        }
        topicHandler({ ...wire, message: decodeError(wire.message) }, responder);
      };
      win.addEventListener('message', listener);
      return () => win.removeEventListener('message', listener);
    },
    post(frameWindow: Window, data: TopicData, replyHandler: ReplyHandler): boolean {
      const to = targets();
      if (to.length === 0) return false;
      channels.set(data.channelId, replyHandler);
      for (const o of to) send(frameWindow, data, false, o);
      return true;
    },
  };
}

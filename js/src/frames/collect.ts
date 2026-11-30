// Messaging mode (api-frames.md): this window's partial result, then each in-context frame's
// results in depth-first pre-order, asked over the frame messenger. A frame that does not
// answer the ping is `null` (frame-tested reports it); one that answered the ping but not the
// run within frameWaitTime rejects the whole run.
import { NO_ANSWER, type FrameComms } from './comms.js';
import type { LocalResult } from './local.js';
import type { FrameContext, PartialResult } from './types.js';

export const PING = 'axe.ping';
export const START = 'axe.start';

export interface FrameWaits {
  iframes: boolean;
  pingWaitTime: number;
  frameWaitTime: number;
}

export interface StartMessage {
  /** The whole frame context, as getFrameContexts gives it: the frame reads `initiator` and
   * `focusable` from it (frame-focusable-content), as a runPartial frame does. */
  context: FrameContext;
  options: Record<string, unknown>;
}

function frameName(t: LocalResult['targets'][number]): string {
  const last = t.spec.selector[t.spec.selector.length - 1];
  return Array.isArray(last) ? last.join(' ') : String(last);
}

function isList(x: unknown): x is (PartialResult | null)[] {
  return Array.isArray(x);
}

export async function collectFrames(
  comms: FrameComms, local: LocalResult, waits: FrameWaits, options: Record<string, unknown>,
): Promise<(PartialResult | null)[]> {
  const list: (PartialResult | null)[] = [local.partial];
  if (!waits.iframes) return list;
  for (const t of local.targets) {
    const win = (t.element as HTMLIFrameElement).contentWindow;
    if (win === null) {
      list.push(null);
      continue;
    }
    if (waits.pingWaitTime > 0) {
      const pong = await comms.request(win, PING, null, waits.pingWaitTime);
      if (pong === NO_ANSWER) {
        list.push(null);
        continue;
      }
    }
    const message: StartMessage = { context: t.context, options };
    const answer = await comms.request(win, START, message, waits.frameWaitTime);
    if (answer === NO_ANSWER) throw new Error(`Axe in frame timed out: ${frameName(t)}`);
    if (!isList(answer)) throw new Error(`glance: frame ${frameName(t)} sent an unexpected answer`);
    list.push(...answer);
  }
  return list;
}

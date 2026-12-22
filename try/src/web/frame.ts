// Runs glance on one snapshot: a sandboxed iframe (scripts allowed, origin opaque: no
// allow-same-origin) loads the Worker's inert copy of the page plus the engine and runner, at
// the cloud browser's viewport size, off screen. The result comes back by postMessage and is
// accepted only from that frame's window. The frame is removed as soon as it answers.
import { TRY } from '../core/config.js';
import type { PageResults, RunnerMessage } from '../core/types.js';

const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);

function isRunnerMessage(v: unknown): v is RunnerMessage {
  if (!isObject(v)) return false;
  if (v.type === 'glance-try-error') return typeof v.message === 'string';
  if (v.type !== 'glance-try-result' || typeof v.elements !== 'number' || !isObject(v.results)) return false;
  const r = v.results;
  return Array.isArray(r.violations) && Array.isArray(r.passes) && Array.isArray(r.incomplete);
}

export interface FrameResult {
  results: PageResults;
  elements: number;
}

export function scanInFrame(host: HTMLElement, src: string, label: string, signal: AbortSignal): Promise<FrameResult> {
  return new Promise((resolve, reject) => {
    const frame = document.createElement('iframe');
    frame.setAttribute('sandbox', 'allow-scripts');
    frame.setAttribute('title', label);
    frame.setAttribute('aria-hidden', 'true');
    frame.setAttribute('tabindex', '-1');
    frame.setAttribute('referrerpolicy', 'no-referrer');
    frame.width = String(TRY.render.viewport.width);
    frame.height = String(TRY.render.viewport.height);
    const done = (): void => {
      window.removeEventListener('message', onMessage);
      signal.removeEventListener('abort', onAbort);
      clearTimeout(timer);
      frame.remove();
    };
    const onMessage = (event: MessageEvent): void => {
      if (event.source !== frame.contentWindow) return;
      done();
      const data: unknown = event.data;
      if (!isRunnerMessage(data)) return reject(new Error('the scan frame sent an unexpected message'));
      if (data.type === 'glance-try-error') return reject(new Error(`glance stopped: ${data.message}`));
      resolve({ results: data.results, elements: data.elements });
    };
    const onAbort = (): void => {
      done();
      reject(signal.reason instanceof Error ? signal.reason : new DOMException('cancelled', 'AbortError'));
    };
    const timer = setTimeout(() => {
      done();
      reject(new Error(`glance did not answer within ${TRY.scanTimeoutMs / 1000} seconds`));
    }, TRY.scanTimeoutMs);
    if (signal.aborted) return onAbort();
    window.addEventListener('message', onMessage);
    signal.addEventListener('abort', onAbort);
    frame.src = src;
    host.append(frame);
  });
}

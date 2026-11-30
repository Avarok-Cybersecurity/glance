// The `preload` run option (docs/spec/options-run.md): before a window's pass, wait for the
// assets the selected rules declare (rules.json `preload`). Only `media` has a consumer; the
// `cssom` asset is accepted and needs no waiting until a rule reads style sheets.
import type { PreloadAsset } from '../generated/rules.js';
import type { EffectiveRule } from './config.js';

/** options-run.md: the object form's `timeout` default, in milliseconds. */
const DEFAULT_TIMEOUT_MS = 10000;
const HAVE_METADATA = 1;
const NETWORK_NO_SOURCE = 3;

export interface PreloadPlan {
  assets: ReadonlySet<PreloadAsset>;
  timeout: number;
}

const needs = (r: EffectiveRule): readonly PreloadAsset[] => r.builtin?.preload ?? [];

/** Rules that need preloaded assets run after all others, so results list them last. */
export function preloadLast(rules: readonly EffectiveRule[]): EffectiveRule[] {
  return [...rules.filter((r) => needs(r).length === 0), ...rules.filter((r) => needs(r).length > 0)];
}

/** `true` or absent: every needed asset; `false`: none; `{ assets, timeout }`: those named.
 * An object without an `assets` array is not an error (observed) and preloads as `true`. */
export function preloadPlan(option: unknown, rules: readonly EffectiveRule[]): PreloadPlan {
  const needed = new Set(rules.filter((r) => r.enabled).flatMap(needs));
  if (option === false) return { assets: new Set(), timeout: 0 };
  if (typeof option !== 'object' || option === null) return { assets: needed, timeout: DEFAULT_TIMEOUT_MS };
  const o = option as { assets?: unknown; timeout?: unknown };
  const timeout = typeof o.timeout === 'number' ? o.timeout : DEFAULT_TIMEOUT_MS;
  if (!Array.isArray(o.assets)) return { assets: needed, timeout };
  const named = new Set(o.assets.map(String));
  return { assets: new Set([...needed].filter((a) => named.has(a))), timeout };
}

/** Settles when the media element has its metadata, or can never load any. */
function metadata(e: HTMLMediaElement): Promise<void> {
  if (e.readyState >= HAVE_METADATA || e.networkState === NETWORK_NO_SOURCE || e.error !== null) return Promise.resolve();
  return new Promise((resolve) => {
    const done = (): void => {
      e.removeEventListener('loadedmetadata', done);
      e.removeEventListener('error', done, true);
      resolve();
    };
    e.addEventListener('loadedmetadata', done);
    e.addEventListener('error', done, true);
  });
}

/** Waits for the planned assets of `doc`, at most `plan.timeout` ms; the run goes on after. */
export async function preload(doc: Document, plan: PreloadPlan): Promise<void> {
  if (!plan.assets.has('media')) return;
  const media = Array.from(doc.querySelectorAll<HTMLMediaElement>('audio, video'));
  if (media.length === 0) return;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const expiry = new Promise<void>((resolve) => { timer = setTimeout(resolve, plan.timeout); });
  await Promise.race([Promise.all(media.map(metadata)).then(() => undefined), expiry]);
  clearTimeout(timer);
}

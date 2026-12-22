// The live comparison's way to a page of another site (demo/boot.mjs, docs/design/09-live-demo.md):
// the page is rendered by the cloud browser through the same route, guards, rate limit and monthly
// budget as Try now's scans, and the comparison runs in the snapshot's compare-mode frame, where
// demo/remote/frame.mjs loads each engine. Bundled to /try/compare.js.
import type { FrameMode } from '../core/types.js';
import { api, ApiFailure } from './api.js';

export { ApiFailure };

export interface ComparePage {
  /** Where the cloud browser ended up, the page's title and the compare-mode frame's path. */
  url: string;
  title: string;
  frame: string;
}

const COMPARE: FrameMode = 'compare';

export async function renderForCompare(url: string, signal: AbortSignal): Promise<ComparePage> {
  const page = await api.render(url, null, signal);
  const frame = new URL(page.frame, window.location.href);
  frame.searchParams.set('mode', COMPARE);
  return { url: page.url, title: page.title, frame: `${frame.pathname}${frame.search}` };
}

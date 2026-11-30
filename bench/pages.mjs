// Every benchmark page, in one place (docs/design/07-bench.md 7.1): the recorded documentation
// pages (replayed from HAR, bench/phase0/pages.mjs), the generated ~300-element app page, and
// the generated ~15k-element stress page (bench/contrast/stress.mjs). Generated pages are
// deterministic: the same markup on every call.
import { stressPage } from './contrast/stress.mjs';
import { PAGES as RECORDED } from './phase0/pages.mjs';

const item = (i) => `<li><a href="#r${i}">Room ${i}</a> <button aria-label="Mute ${i}">x</button><span style="color:#777">note ${i}</span></li>`;

/** The small-page risk: a ~300-element app-like page (phase 0's synthetic-small). */
export function smallPage() {
  return `<!doctype html><html lang="en"><head><title>t</title></head><body><header><nav><ul>${Array.from({ length: 40 }, (_, i) => item(i)).join('')}</ul></nav></header><main><h1>Chat</h1><form><label for=m>Message</label><input id=m><button>Send</button></form>${Array.from({ length: 40 }, (_, i) => `<p>Message <strong>${i}</strong> <a href="#">link</a></p>`).join('')}</main></body></html>`;
}

export { stressPage };

/** id -> { url } for a page replayed from `<harDir>/<id>.har`, or { html } for a generated one. */
export const WORKLOADS = {
  ...Object.fromEntries(RECORDED.map(({ id, url }) => [id, { url }])),
  'app-small': { html: smallPage() },
  stress: { html: stressPage() },
};

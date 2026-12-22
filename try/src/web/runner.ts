// Runs inside the scan frame, after the engine script (/demo/glance.min.js) defined window.axe.
// Waits for the snapshot's images and fonts, runs every rule, and posts a trimmed result to the
// parent. The frame's document is an opaque origin, but its URL is on this site, and the frame
// may only be embedded by this site (frame-ancestors 'self'): the parent's origin is the URL's.
import type { Impact } from '../core/config.js';
import type { PageResults, RuleOutcome, RunnerMessage } from '../core/types.js';

interface AxeRule {
  id: string;
  impact?: Impact | null;
  help: string;
  helpUrl: string;
  nodes: Array<{ impact?: Impact | null }>;
}
interface AxeResults {
  violations: AxeRule[];
  passes: AxeRule[];
  incomplete: AxeRule[];
}
interface Engine {
  run(context: Document, options: { iframes: boolean }): Promise<AxeResults>;
}

const parentOrigin = new URL(window.location.href).origin;

const trim = (rules: readonly AxeRule[]): RuleOutcome[] =>
  rules.map((r) => ({ id: r.id, impact: r.impact ?? null, help: r.help, helpUrl: r.helpUrl, nodes: r.nodes.map((n) => ({ impact: n.impact ?? null })) }));

function post(message: RunnerMessage): void {
  window.parent.postMessage(message, parentOrigin);
}

async function loaded(): Promise<void> {
  if (document.readyState !== 'complete') await new Promise((r) => window.addEventListener('load', r, { once: true }));
  await document.fonts.ready;
}

async function main(): Promise<void> {
  const engine = (window as unknown as { axe?: Engine }).axe;
  if (engine === undefined) throw new Error('the engine did not load');
  await loaded();
  // The snapshot's frames are empty (their content is not rendered), so they are not entered.
  const r = await engine.run(document, { iframes: false });
  const results: PageResults = { violations: trim(r.violations), passes: trim(r.passes), incomplete: trim(r.incomplete) };
  post({ type: 'glance-try-result', results, elements: document.getElementsByTagName('*').length });
}

main().catch((e: unknown) => post({ type: 'glance-try-error', message: e instanceof Error ? e.message : String(e) }));

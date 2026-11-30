// One sample of a whole run, and the statistics over samples. Pure apart from the Playwright
// page it is handed: no file, network or clock reads of its own beyond the page's timers.

/** docs/design/07-bench.md 7.2, plus `full`: every rule the engine lists (axe.getRules()), and
 * `common`: runOnly the rules both engines list, the one configuration that runs the same rule
 * set under both (the others run what each engine implements; rule counts are recorded). */
export const CONFIGS = ['citadel-tags', 'default', 'full', 'common'];
export const CITADEL_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
export const ENGINES = ['axe-core', 'glance'];

/** Runs in the page: axe.run under `config`, timed with performance.now(), with counts only. */
export async function runInPage({ config, tags, common }) {
  const ids = config === 'common' ? common : window.axe.getRules().map((r) => r.ruleId);
  const options = config === 'citadel-tags' ? { runOnly: { type: 'tag', values: tags } }
    : config === 'default' ? {} : { runOnly: { type: 'rule', values: ids } };
  const t = performance.now();
  const res = await window.axe.run(document, options);
  const ms = performance.now() - t;
  const nodes = (g) => res[g].reduce((s, x) => s + x.nodes.length, 0);
  return {
    ms,
    rules: res.violations.length + res.passes.length + res.incomplete.length + res.inapplicable.length,
    nodes: { violations: nodes('violations'), passes: nodes('passes'), incomplete: nodes('incomplete') },
    elements: document.getElementsByTagName('*').length,
  };
}

/** One sample on a freshly loaded `page`: inject wall time (Node side), then run time. */
export async function sample(page, source, config, common) {
  const t = performance.now();
  await page.evaluate(source);
  const injectMs = performance.now() - t;
  const run = await page.evaluate(runInPage, { config, tags: CITADEL_TAGS, common });
  return { injectMs, runMs: run.ms, rules: run.rules, nodes: run.nodes, elements: run.elements };
}

/** The rule ids both engines list, from a blank page per engine. */
export async function commonRules(browser, sources) {
  const lists = [];
  for (const source of sources) {
    const page = await browser.newPage();
    await page.evaluate(source);
    lists.push(new Set(await page.evaluate(() => window.axe.getRules().map((r) => r.ruleId))));
    await page.close();
  }
  return [...lists[0]].filter((id) => lists.every((l) => l.has(id))).sort();
}

export function median(xs) {
  if (xs.length === 0) throw new Error('median of no samples');
  const s = [...xs].sort((a, b) => a - b);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

const r2 = (x) => Math.round(x * 100) / 100;

/** The JSONL fields for one engine's samples in one cell. A recorded page can differ by an
 * element between loads (wiki-ww2: 16,917 or 16,918), so the element range is recorded; the
 * rule count must not vary. */
export function summarise(samples) {
  const last = samples[samples.length - 1];
  for (const s of samples) if (s.rules !== last.rules) throw new Error('samples of one cell ran different rule counts');
  const els = samples.map((s) => s.elements);
  const stat = (f) => ({ median: r2(median(samples.map(f))), samples: samples.map((s) => r2(f(s))) });
  return {
    rules: last.rules, elements: last.elements, elements_range: [Math.min(...els), Math.max(...els)], nodes: last.nodes, reps: samples.length,
    inject_ms: stat((s) => s.injectMs), run_ms: stat((s) => s.runMs), end_to_end_ms: stat((s) => s.injectMs + s.runMs),
  };
}

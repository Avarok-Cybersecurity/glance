// One sample of a whole run, and the statistics over samples. Pure apart from the Playwright
// page it is handed: no file, network or clock reads of its own beyond the page's timers.

/** docs/design/07-bench.md 7.2, plus `full`: every rule the engine lists (axe.getRules()),
 * `common`: runOnly the rules both engines list, the one configuration that runs the same rule
 * set under both (the others run what each engine implements; rule counts are recorded), and
 * `common-fast`: `common` in glance's fast mode, measured under glance only. */
export const CONFIGS = ['citadel-tags', 'default', 'full', 'common', 'common-fast'];
export const CITADEL_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
export const ENGINES = ['axe-core', 'glance'];

const known = (config) => {
  if (!CONFIGS.includes(config)) throw new Error(`unknown configuration ${config}`);
};

/** The engines a configuration measures: axe-core has no fast mode, so not under common-fast. */
export function enginesFor(config) {
  known(config);
  return config === 'common-fast' ? ['glance'] : ENGINES;
}

/** The axe.run options of `config`, given the tag list, the common rule ids and the engine's
 * own rule ids (`all`). */
export function runOptions(config, { tags, common, all }) {
  known(config);
  if (config === 'citadel-tags') return { runOnly: { type: 'tag', values: tags } };
  if (config === 'default') return {};
  if (config === 'full') return { runOnly: { type: 'rule', values: all } };
  const options = { runOnly: { type: 'rule', values: common } };
  return config === 'common-fast' ? { ...options, fast: true } : options;
}

/** Runs in the page: axe.run with `options`, timed with performance.now(); returns each group's
 * rule ids with their node counts (tally() sums them outside the page). */
export async function runInPage({ options }) {
  const t = performance.now();
  const res = await window.axe.run(document, options);
  const ms = performance.now() - t;
  const slim = (g) => res[g].map((x) => ({ id: x.id, nodes: x.nodes.length }));
  const groups = { violations: slim('violations'), passes: slim('passes'), incomplete: slim('incomplete'), inapplicable: slim('inapplicable') };
  return { ms, groups, elements: document.getElementsByTagName('*').length };
}

const nodeCount = (r) => (Array.isArray(r.nodes) ? r.nodes.length : r.nodes);

/** The rules that ran, each counted once though its nodes may land in several groups, and the
 * node count of each reported group. */
export function tally(groups) {
  const ids = new Set(['violations', 'passes', 'incomplete', 'inapplicable'].flatMap((g) => groups[g].map((r) => r.id)));
  const nodes = (g) => groups[g].reduce((s, r) => s + nodeCount(r), 0);
  return { rules: ids.size, nodes: { violations: nodes('violations'), passes: nodes('passes'), incomplete: nodes('incomplete') } };
}

/** One sample on a freshly loaded `page`: inject wall time (Node side), then run time. */
export async function sample(page, source, config, common) {
  const t = performance.now();
  await page.evaluate(source);
  const injectMs = performance.now() - t;
  const all = await page.evaluate(() => window.axe.getRules().map((r) => r.ruleId));
  const run = await page.evaluate(runInPage, { options: runOptions(config, { tags: CITADEL_TAGS, common, all }) });
  return { injectMs, runMs: run.ms, ...tally(run.groups), elements: run.elements };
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

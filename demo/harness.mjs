// The measurement harness, shared by the live comparison (demo/boot.mjs) and the committed browser
// benchmark (bench/browser/run.mjs), so the site measures exactly what the record measured.
// Browser only. Each engine gets its own same-origin iframe holding a fresh copy of the sample
// page; its script is loaded there with <script src> (with its integrity hash), and the parent
// calls that frame's axe.run. The site's CSP requires Trusted Types, so the two sinks used here
// (srcdoc and script src) go through policies that accept only what this module passes them.

const pagesSeen = new Set();
const parentPolicy = globalThis.trustedTypes?.createPolicy('glance-demo', {
  createHTML: (html) => {
    if (!pagesSeen.has(html)) throw new TypeError('glance-demo: not a sample page');
    return html;
  },
});

export const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  const mid = s.length >> 1;
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
};

/** Fisher-Yates over a copy; `random` returns [0, 1). */
export function shuffle(xs, random = Math.random) {
  const out = [...xs];
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}

const once = (target, event) => new Promise((resolve, reject) => {
  target.addEventListener(event, resolve, { once: true });
  target.addEventListener('error', () => reject(new Error(`${event} failed`)), { once: true });
});

/** A fresh sandboxed same-origin iframe in `container` holding `page` ({ html, css }). */
export async function openFrame(container, page, title) {
  pagesSeen.add(page.html);
  const frame = document.createElement('iframe');
  frame.title = title;
  frame.setAttribute('sandbox', 'allow-scripts allow-same-origin');
  const loaded = once(frame, 'load');
  frame.srcdoc = parentPolicy === undefined ? page.html : parentPolicy.createHTML(page.html);
  container.replaceChildren(frame);
  await loaded;
  const win = frame.contentWindow;
  const sheet = new win.CSSStyleSheet();
  sheet.replaceSync(page.css);
  frame.contentDocument.adoptedStyleSheets = [sheet];
  return frame;
}

/**
 * Loads an engine script into `frame`: "download + start-up" is from inserting the <script> to its
 * load event, which covers fetch, parse, compile and the script's own set-up.
 */
export async function loadEngine(frame, src, integrity) {
  const win = frame.contentWindow;
  const policy = win.trustedTypes?.createPolicy('glance-demo-engine', {
    createScriptURL: (url) => {
      if (url !== src) throw new TypeError('glance-demo-engine: not an engine script');
      return url;
    },
  });
  const script = frame.contentDocument.createElement('script');
  script.integrity = integrity;
  const loaded = once(script, 'load');
  const t0 = performance.now();
  script.src = policy === undefined ? src : policy.createScriptURL(src);
  frame.contentDocument.head.append(script);
  await loaded;
  const ms = performance.now() - t0;
  if (typeof win.axe?.run !== 'function') throw new Error(`${src} did not define axe.run`);
  const entry = win.performance.getEntriesByName(new URL(src, location.href).href)[0];
  return { ms, bytes: entry?.decodedBodySize ?? 0, transferred: entry?.transferSize ?? 0 };
}

/** One axe.run in `frame` over its own document, timed. */
export async function runEngine(frame, rules) {
  const win = frame.contentWindow;
  const t0 = performance.now();
  const results = await win.axe.run(frame.contentDocument, { runOnly: { type: 'rule', values: rules } });
  return { ms: performance.now() - t0, results };
}

/** Counts, plus each failing or incomplete rule's node targets, for the equivalence check. */
export function summarize(results) {
  const targets = (list) => Object.fromEntries(list.map((r) => [r.id, r.nodes.map((n) => JSON.stringify(n.target)).sort()]));
  return {
    violations: results.violations.length, passes: results.passes.length, incomplete: results.incomplete.length,
    failing: { violations: targets(results.violations), incomplete: targets(results.incomplete) },
  };
}

/** The rule ids and targets on which two summaries differ; empty when equivalent. */
export function differences(a, b) {
  const out = [];
  for (const kind of ['violations', 'incomplete']) {
    const ids = new Set([...Object.keys(a.failing[kind]), ...Object.keys(b.failing[kind])]);
    for (const id of [...ids].sort()) {
      const x = a.failing[kind][id], y = b.failing[kind][id];
      if (x === undefined || y === undefined) out.push(`${id} (${kind}): reported by one engine only`);
      else if (JSON.stringify(x) !== JSON.stringify(y)) out.push(`${id} (${kind}): different nodes`);
    }
  }
  return out;
}

/** The engines, the rules and the pages, from the dialog's data attributes and /demo/config.json. */
export async function loadSetup(dialog) {
  const res = await fetch(dialog.dataset.config);
  if (!res.ok) throw new Error(`${dialog.dataset.config}: HTTP ${res.status}`);
  const config = await res.json();
  const engines = ['axe', 'glance'].map((id) => ({ id, src: dialog.dataset[`${id}Src`], integrity: dialog.dataset[`${id}Integrity`] }));
  return { engines, rules: config.rules, pages: config.pages };
}

/**
 * An engine host: where one engine is loaded and run. This one is a fresh sandboxed same-origin
 * iframe in `container` holding `page`, driven directly. demo/remote/host.mjs is the other kind, a
 * frame of another origin driven by messages; both answer the same three calls.
 */
export function localHost(container, page, title) {
  let frame;
  return {
    async load(engine) {
      frame = await openFrame(container, page, title);
      return loadEngine(frame, engine.src, engine.integrity);
    },
    async run(rules) {
      const { ms, results } = await runEngine(frame, rules);
      return { ms, summary: summarize(results) };
    },
    async elements() {
      return frame.contentDocument.getElementsByTagName('*').length;
    },
  };
}

/**
 * One comparison, as events, so the dialog and the benchmark measure the same way: each engine
 * (random order, one at a time) gets a fresh host (`hostFor(engine)`), a script load and a first
 * run; then `warmRuns` rounds rerun the loaded engines, each round in random order.
 */
export async function* compare({ setup, hostFor, warmRuns }) {
  const hosts = {};
  const summaries = {};
  for (const engine of shuffle(setup.engines)) {
    const host = hostFor(engine);
    yield { type: 'load', engine: engine.id, ...(await host.load(engine)) };
    const first = await host.run(setup.rules);
    hosts[engine.id] = host;
    summaries[engine.id] = first.summary;
    yield { type: 'first', engine: engine.id, ms: first.ms, summary: first.summary };
  }
  yield* warmRounds({ setup, hosts, summaries, warmRuns });
}

/** `warmRuns` rounds on already-loaded hosts; ends with the page size and the equivalence. */
export async function* warmRounds({ setup, hosts, summaries, warmRuns }) {
  for (let round = 1; round <= warmRuns; round++) {
    for (const engine of shuffle(setup.engines)) {
      const run = await hosts[engine.id].run(setup.rules);
      yield { type: 'warm', engine: engine.id, round, ms: run.ms };
    }
  }
  const elements = await Object.values(hosts)[0].elements();
  yield { type: 'done', hosts, summaries, elements, differences: differences(summaries.axe, summaries.glance) };
}

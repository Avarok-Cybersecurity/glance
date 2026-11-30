// Where a glance run's time goes, from a V8 CPU profile (CDP Profiler) of the profile build
// (scripts/build-wasm.sh --names, scripts/build-js.mjs --profile). Pure: profile and bundle text
// in, totals out. Each sample's time goes to one category, decided by walking its stack from
// the root: the outermost frame that names a phase wins, so a rule's helpers count toward the
// rule, and the browser natives a phase calls count toward it. A host read (js/src/host, the
// core asking the page for styles, boxes or hit tests) is charged as `host <method>` whoever
// asked, and time in the wasm bindings themselves as the boundary.

const JS_PHASES = [
  [/^js\/src\/(collector|generated)\//, 'collector'],
  [/^js\/src\/utils\/(selector|shadow-select)\.ts$/, 'selectors'],
  [/^js\/src\/wasm\.ts$/, 'serialisation'],
  [/^js\/src\/api\/source\.ts$/, 'html snippets (node.html)'],
  [/^js\/src\/(frames\/|api\/(reporters|pipeline)\.ts$)/, 'aggregation'],
  [/^js\/wasm-pkg\//, 'boundary'],
];
const HOST = /^js\/src\/host\//;
const NON_FINAL = new Set(['aggregation', 'boundary']);
const WASM_PHASES = [
  [/::select::/, () => 'selectors'],
  [/serde|::convert::|json/i, () => 'serialisation'],
  [/::facts::/, () => 'facts'],
];
const NATIVE = { '(garbage collector)': 'gc', '(program)': 'browser', '(idle)': 'idle', parse: 'serialisation', stringify: 'serialisation' };

/** Line ranges of the bundle's modules, from esbuild's `// js/src/...` region comments. */
export function moduleMap(bundle) {
  const starts = [];
  bundle.split('\n').forEach((l, i) => {
    const m = l.match(/^\s*\/\/ (js\/(?:src|wasm-pkg)\/\S+\.[jt]s)$/);
    if (m) starts.push([i, m[1]]);
  });
  return (line) => {
    let found;
    for (const [i, mod] of starts) { if (i <= line) found = mod; else break; }
    return found;
  };
}

/** A frame inside glance_a11y::rules:: names its rule by a path segment equal to a rule id
 * (snake case); the rule modules are named after their rules. */
function ruleOf(fn, ruleIds) {
  const m = fn.match(/::rules::(\S+)/);
  if (!m) return undefined;
  const seg = m[1].split('::').find((x) => ruleIds.has(x));
  return seg === undefined ? 'rules (shared helpers)' : `rule ${seg.replace(/_/g, '-')}`;
}

function frameCategory(frame, moduleAt, bundleUrl, ruleIds) {
  const { functionName: fn, url, lineNumber } = frame;
  if (url === bundleUrl) {
    const mod = moduleAt(lineNumber);
    const hit = JS_PHASES.find(([re]) => mod !== undefined && re.test(mod));
    return hit === undefined ? undefined : { name: hit[1], final: !NON_FINAL.has(hit[1]) };
  }
  if (url.startsWith('wasm://')) {
    const rule = ruleOf(fn, ruleIds);
    if (rule !== undefined) return { name: rule, final: true };
    for (const [re, name] of WASM_PHASES) {
      const m = fn.match(re);
      if (m) return { name: name(m), final: true };
    }
    return { name: 'engine (dispatch, other wasm)', final: false };
  }
  if (url === '' && NATIVE[fn] !== undefined) return { name: NATIVE[fn], final: true };
  return undefined;
}

/** { category -> ms }, { function -> self ms } and the profiled total, from a CDP profile;
 * `ruleIds` are the engine's rule ids (axe.getRules()). */
export function attribute(profile, bundle, bundleUrl, ruleIds) {
  const moduleAt = moduleMap(bundle);
  const snake = new Set(ruleIds.map((id) => id.replace(/-/g, '_')));
  const byId = new Map(profile.nodes.map((n) => [n.id, n]));
  const parent = new Map();
  for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
  const memo = new Map();
  const categoryOf = (id) => {
    if (memo.has(id)) return memo.get(id);
    const stack = [];
    for (let at = id; at !== undefined; at = parent.get(at)) stack.unshift(byId.get(at).callFrame);
    let cat = 'other (api, browser)';
    const host = stack.find((f) => f.url === bundleUrl && HOST.test(moduleAt(f.lineNumber) ?? ''));
    if (host !== undefined) {
      memo.set(id, `host ${host.functionName.replace(/^.*\./, '')}`);
      return memo.get(id);
    }
    for (const f of stack) {
      const c = frameCategory(f, moduleAt, bundleUrl, snake);
      if (c === undefined) continue;
      cat = c.name;
      if (c.final) break;
    }
    memo.set(id, cat);
    return cat;
  };
  const categories = {}, self = {};
  let total = 0;
  profile.samples.forEach((id, i) => {
    const ms = (profile.timeDeltas[i + 1] ?? 0) / 1000;
    total += ms;
    const cat = categoryOf(id);
    categories[cat] = (categories[cat] ?? 0) + ms;
    const f = byId.get(id).callFrame;
    const where = f.url === bundleUrl ? moduleAt(f.lineNumber) : f.url.startsWith('wasm://') ? 'wasm' : 'native';
    const key = `${f.functionName.replace(/\[[0-9a-f]{16}\]/g, '') || '(anonymous)'} [${where}]`;
    self[key] = (self[key] ?? 0) + ms;
  });
  return { total, categories, self };
}

// axe.run (docs/spec/api-run.md): argument forms, validation, concurrency, and the pipeline
// collect -> evaluate (wasm core) -> report.
import { resolveContext, isContextSpec } from '../collector/context.js';
import { pack } from '../collector/pack.js';
import { collect } from '../collector/walk.js';
import { PageHost } from '../host/host.js';
import type { Config } from './config.js';
import type { CoreOptions, CoreOutput, Engine } from './core-types.js';
import { normalizeRunOptions, runCheckOverrides, selectRules, type RunOptions } from './options.js';
import { toRaw } from './raw.js';
import type { Reporters } from './reporters.js';
import type { Environment, ReporterFn } from './reporter-types.js';
import { environment } from './environment.js';
import { PhaseTimer } from './timer.js';

export const CONCURRENT =
  'Axe is already running. Use `await axe.run()` to wait for the previous run to finish before starting a new run.';
const INVALID = 'axe.run arguments are invalid';
const GROUPS = ['violations', 'incomplete', 'passes', 'inapplicable'];
const SHAPED_REPORTERS = new Set(['v1', 'v2', 'no-passes']);

export type Callback = (err: unknown, results?: unknown) => void;
export interface RunDeps {
  win: Window;
  config: Config;
  reporters: Reporters;
  loadEngine: () => Promise<Engine>;
  log: (line: string) => void;
}
export interface RunState { running: boolean }

interface Parsed { context: unknown; options: RunOptions; callback: Callback | undefined }

const isPlainObject = (x: unknown): x is RunOptions =>
  typeof x === 'object' && x !== null && !Array.isArray(x) && !isContextSpec(x);

/** Left-to-right disambiguation of (context?, options?, callback?). */
export function parseArgs(args: readonly unknown[], doc: Document): Parsed {
  const [a, b, c] = args;
  const fn = (x: unknown): x is Callback => typeof x === 'function';
  if (fn(a)) return { context: doc, options: {}, callback: a };
  const rest = (opts: unknown, cb: unknown, context: unknown): Parsed => {
    if (fn(opts)) return { context, options: {}, callback: opts };
    if (opts !== undefined && !isPlainObject(opts)) throw new TypeError(INVALID);
    if (cb !== undefined && !fn(cb)) throw new TypeError(INVALID);
    return { context, options: opts ?? {}, callback: cb };
  };
  if (a === undefined) return rest(b, c, doc);
  if (isContextSpec(a)) return rest(b, c, a);
  if (isPlainObject(a)) {
    if (b !== undefined && !fn(b)) throw new TypeError(INVALID);
    return { context: doc, options: a, callback: b };
  }
  throw new TypeError(INVALID);
}

interface Prepared {
  packed: Uint8Array;
  host: PageHost;
  nodes: readonly Node[];
  core: CoreOptions;
  reporterOptions: Record<string, unknown>;
  reporterName: unknown;
  reporter: string | ReporterFn;
}

function prepare(deps: RunDeps, p: Parsed, timer: PhaseTimer): Prepared {
  const registry = deps.config.effectiveRules();
  const normalized = normalizeRunOptions(p.options, new Set(registry.map((r) => r.id)));
  const selected = selectRules(normalized, registry);
  const ctx = resolveContext(p.context, deps.win.document);
  const reporterName = normalized.reporter ?? deps.config.reporter;
  const effective = deps.reporters.resolve(reporterName, deps.config.reporter);
  const shaped = typeof effective === 'string' && SHAPED_REPORTERS.has(effective);
  const checks: CoreOptions['checks'] = {};
  const runChecks = runCheckOverrides(normalized.checks);
  for (const r of selected) {
    for (const c of r.entry.checks) checks[c.id] = deps.config.checkSettings(c.id, runChecks.get(c.id));
  }
  const resultTypes = Array.isArray(normalized.resultTypes)
    ? normalized.resultTypes.filter((g): g is string => typeof g === 'string' && GROUPS.includes(g))
    : null;
  const core: CoreOptions = {
    rules: selected.map((r) => ({ id: r.id, impact: r.impact, reviewOnFail: r.reviewOnFail })),
    checks,
    page: ctx.page,
    selectors: !shaped || normalized.selectors !== false,
    ancestry: !shaped || normalized.ancestry === true,
    xpath: !shaped || normalized.xpath === true,
    absolutePaths: normalized.absolutePaths === true,
    resultTypes,
  };
  const reporterOptions: Record<string, unknown> = { ...normalized };
  if (!('reporter' in reporterOptions)) reporterOptions.reporter = reporterName;
  const collected = timer.phase('collect', () => collect(deps.win.document, ctx.sets));
  const packed = pack(collected.tables, collected.strings);
  const host = new PageHost(deps.win, collected.nodes, collected.rows);
  return { packed, host, nodes: collected.nodes, core, reporterOptions, reporterName, reporter: effective };
}

async function execute(deps: RunDeps, prep: Prepared, timer: PhaseTimer, options: RunOptions): Promise<unknown> {
  const engine = await deps.loadEngine();
  const out = timer.phase('evaluate', () =>
    JSON.parse(engine.run(prep.packed, JSON.stringify(prep.core), prep.host)) as CoreOutput);
  const env: Environment = environment(deps.win);
  return timer.phaseAsync('report', () => {
    const rules = new Map(deps.config.effectiveRules().map((r) => [r.id, r]));
    const raw = toRaw({
      nodes: prep.nodes, rules, helpUrl: (r) => deps.config.helpUrl(r),
      noHtml: deps.config.noHtml, elementRef: options.elementRef === true,
    }, out);
    const reporter = deps.reporters.fn(prep.reporter);
    deps.reporters.env = env;
    return new Promise<unknown>((resolve, reject) => {
      try {
        reporter(raw, prep.reporterOptions, resolve, reject);
      } catch (e) {
        reject(e);
      }
    });
  });
}

export function run(deps: RunDeps, state: RunState, args: readonly unknown[]): Promise<unknown> | undefined {
  let parsed: Parsed;
  try {
    parsed = parseArgs(args, deps.win.document);
  } catch (e) {
    const cb = args.find((x): x is Callback => typeof x === 'function');
    if (cb !== undefined) return void cb(e);
    return Promise.reject(e);
  }
  const { callback } = parsed;
  const fail = (e: unknown): Promise<unknown> | undefined => {
    if (callback !== undefined) return void callback(e);
    return Promise.reject(e);
  };
  if (state.running) return fail(new Error(CONCURRENT));
  const timer = new PhaseTimer(parsed.options.performanceTimer === true, deps.log);
  let prep: Prepared;
  try {
    prep = prepare(deps, parsed, timer);
  } catch (e) {
    return fail(e);
  }
  state.running = true;
  const done = execute(deps, prep, timer, parsed.options).then(
    (v) => { state.running = false; timer.total(); return v; },
    (e: unknown) => { state.running = false; throw e; },
  );
  if (callback === undefined) return done;
  done.then((v) => callback(null, v), (e: unknown) => callback(e));
  return undefined;
}

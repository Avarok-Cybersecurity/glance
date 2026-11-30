// axe.run (docs/spec/api-run.md): argument forms, validation, concurrency, and the pipeline
// collect -> evaluate (wasm core) -> report.
import { isContextSpec } from '../collector/context.js';
import { collectFrames } from '../frames/collect.js';
import { finishRaw } from '../frames/finish.js';
import { environment } from './environment.js';
import { frameWaits, resultTypes, type RunOptions } from './options.js';
import { chooseReporter, local, pathFlags, prepare, report, type Prepared, type Runtime } from './pipeline.js';
import { PhaseTimer } from './timer.js';

export const CONCURRENT =
  'Axe is already running. Use `await axe.run()` to wait for the previous run to finish before starting a new run.';
const INVALID = 'axe.run arguments are invalid';

export type Callback = (err: unknown, results?: unknown) => void;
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

async function execute(rt: Runtime, prep: Prepared, timer: PhaseTimer): Promise<unknown> {
  await rt.external.load();
  const choice = chooseReporter(rt, prep.options);
  const localResult = await local(rt, prep, timer, pathFlags(prep.options, choice), prep.options.elementRef === true);
  const partials = await collectFrames(rt.comms, localResult, frameWaits(prep.options), prep.options);
  return timer.phaseAsync('report', () => {
    const { raw } = finishRaw({ config: rt.config, engine: rt.engine() }, partials, resultTypes(prep.options));
    return report(rt, raw, choice, prep.options, environment(rt.win));
  });
}

/** `settled` runs when the run ends either way (the run discards the setup() tree, api-run.md). */
export function run(rt: Runtime, state: RunState, args: readonly unknown[], settled: () => void): Promise<unknown> | undefined {
  let parsed: Parsed;
  try {
    parsed = parseArgs(args, rt.win.document);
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
  const timer = new PhaseTimer(parsed.options.performanceTimer === true, rt.log);
  let prep: Prepared;
  try {
    prep = prepare(rt, parsed.context, parsed.options, false);
  } catch (e) {
    return fail(e);
  }
  state.running = true;
  const done = execute(rt, prep, timer).then(
    (v) => { state.running = false; settled(); timer.total(); return v; },
    (e: unknown) => { state.running = false; settled(); throw e; },
  );
  if (callback === undefined) return done;
  done.then((v) => callback(null, v), (e: unknown) => callback(e));
  return undefined;
}

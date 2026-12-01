// The steps shared by run, runPartial, finishRun and a frame's answer to axe.start: synchronous
// validation, this window's pass, and handing raw results to a reporter.
import { NO_INCLUDE } from '../collector/context.js';
import { hostsInFocusOrder, splitContext, type SplitContext } from '../frames/context.js';
import { hostShown } from '../frames/frame-size.js';
import type { FrameComms } from '../frames/comms.js';
import { localPass, type LocalResult, type PathFlags } from '../frames/local.js';
import type { CheckOverride, Config, EffectiveRule } from './config.js';
import type { Engine } from './core-types.js';
import type { ExternalApis } from './external-apis.js';
import { evaluateJsRules } from './js-rules.js';
import { preload, preloadPlan } from './preload.js';
import { fastMode, normalizeRunOptions, runCheckOverrides, selectRules, type RunOptions } from './options.js';
import type { Reporters } from './reporters.js';
import type { Environment, RawRule, ReporterFn } from './reporter-types.js';
import type { PhaseTimer } from './timer.js';

export interface Runtime {
  win: Window;
  config: Config;
  reporters: Reporters;
  engine: () => Engine;
  log: (line: string) => void;
  comms: FrameComms;
  external: ExternalApis;
}

export interface Prepared {
  split: SplitContext;
  options: RunOptions;
  rules: EffectiveRule[];
  /** The run's `checks` option, by check id. */
  checks: ReadonlyMap<string, CheckOverride>;
  /** The run started in this window (false when a parent asked this frame to run). */
  initiator: boolean;
  /** Every frame hosting this window is in the focus order (the frame context's `focusable`). */
  inFocusOrder: boolean;
  /** The frame hosting this window can show content (the frame context's `size`). */
  hostShown: boolean;
}

const SHAPED_REPORTERS = new Set(['v1', 'v2', 'no-passes']);

const FRAME_NO_INCLUDE = 'No elements found for include in frame Context';

/** Option and context errors, thrown before any work starts (api-run.md). */
export function prepare(rt: Runtime, context: unknown, options: RunOptions, inFrame: boolean): Prepared {
  const registry = rt.config.effectiveRules();
  const normalized = normalizeRunOptions(options, new Set(registry.map((r) => r.id)));
  const rules = selectRules(normalized, registry);
  try {
    const split = splitContext(context, rt.win.document);
    const checks = runCheckOverrides(normalized.checks);
    return { split, options: normalized, rules, checks, initiator: !inFrame, inFocusOrder: inFrame ? hostsInFocusOrder(context) : true, hostShown: inFrame ? hostShown(context) : true };
  } catch (e) {
    if (inFrame && e instanceof Error && e.message === NO_INCLUDE) throw new Error(FRAME_NO_INCLUDE);
    throw e;
  }
}

/** A context a parent derived for this frame (getFrameContexts) says `initiator: false`. */
export { isFrameContext } from '../frames/context.js';

export interface ReporterChoice {
  name: unknown;
  reporter: string | ReporterFn;
}

export function chooseReporter(rt: Runtime, o: RunOptions): ReporterChoice {
  const name = o.reporter ?? rt.config.reporter;
  return { name, reporter: rt.reporters.resolve(name, rt.config.reporter) };
}

/** Selector kinds to generate: only what a shaping reporter prints, all of them otherwise. */
export function pathFlags(o: RunOptions, choice: ReporterChoice | null): PathFlags {
  const shaped = choice !== null && typeof choice.reporter === 'string' && SHAPED_REPORTERS.has(choice.reporter);
  return {
    selectors: !shaped || o.selectors !== false,
    ancestry: !shaped || o.ancestry === true,
    xpath: !shaped || o.xpath === true,
    absolutePaths: o.absolutePaths === true,
  };
}

export async function local(rt: Runtime, prep: Prepared, timer: PhaseTimer, flags: PathFlags, elementRef: boolean): Promise<LocalResult> {
  await rt.external.load();
  await timer.phaseAsync('preload', () => preload(rt.win.document, preloadPlan(prep.options.preload, prep.rules)));
  return localPass({
    win: rt.win,
    config: rt.config,
    engine: rt.engine,
    internals: rt.external.internals,
    jsRules: (pass, rules, coreEvaluated, page) =>
      evaluateJsRules({ config: rt.config, engine: rt.engine(), page, coreEvaluated, checks: prep.checks }, pass, rules),
  }, {
    split: prep.split,
    initiator: prep.initiator,
    inFocusOrder: prep.inFocusOrder,
    hostShown: prep.hostShown,
    rules: prep.rules,
    checks: prep.checks,
    flags,
    elementRef,
    iframes: prep.options.iframes !== false,
    fast: fastMode(prep.options),
  }, timer);
}

export function report(
  rt: Runtime, raw: RawRule[], choice: ReporterChoice, options: Record<string, unknown>, env: Environment,
): Promise<unknown> {
  const reporterOptions: Record<string, unknown> = { ...options };
  if (!('reporter' in reporterOptions)) reporterOptions.reporter = choice.name;
  const reporter = rt.reporters.fn(choice.reporter);
  rt.reporters.env = env;
  return new Promise<unknown>((resolve, reject) => {
    try {
      reporter(raw, reporterOptions, resolve, reject);
    } catch (e) {
      reject(e);
    }
  });
}

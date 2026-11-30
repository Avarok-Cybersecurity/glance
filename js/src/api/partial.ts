// axe.runPartial, axe.finishRun (api-frames.md), and a frame's side of messaging mode: the
// answers to axe.ping and axe.start, which run this window and its own frames in turn.
import { PING, START, collectFrames, type StartMessage } from '../frames/collect.js';
import { finishRaw } from '../frames/finish.js';
import type { PartialResult } from '../frames/types.js';
import { environment } from './environment.js';
import { frameWaits, normalizeRunOptions, resultTypes, type RunOptions } from './options.js';
import { chooseReporter, isFrameContext, local, pathFlags, prepare, report, type Runtime } from './pipeline.js';
import type { NodeSpec, RawNode } from './reporter-types.js';
import { CONCURRENT, type RunState } from './run.js';
import { PhaseTimer } from './timer.js';

const isOptions = (x: unknown): x is RunOptions => typeof x === 'object' && x !== null && !Array.isArray(x);

/** Partial results cross windows: never carry live elements. A structured clone, not JSON, so a
 * check's data keeps the keys whose value is undefined, as the reference's partial results do. */
function plain(p: PartialResult): PartialResult {
  const strip = (s: NodeSpec): NodeSpec => {
    const { element: _drop, ...rest } = s;
    return rest;
  };
  return structuredClone({ ...p, frames: p.frames.map(strip) });
}

export async function runPartial(rt: Runtime, state: RunState, context: unknown, options: unknown): Promise<PartialResult> {
  if (state.running) throw new Error(CONCURRENT);
  const opts: RunOptions = isOptions(options) ? options : {};
  const ctx = context ?? rt.win.document;
  const prep = prepare(rt, ctx, opts, isFrameContext(ctx));
  state.running = true;
  try {
    const timer = new PhaseTimer(prep.options.performanceTimer === true, rt.log);
    const result = await local(rt, prep, timer, pathFlags(prep.options, null), false);
    return plain(result.partial);
  } finally {
    state.running = false;
  }
}

export async function finishRun(rt: Runtime, partials: unknown, options: unknown): Promise<unknown> {
  const raw: RunOptions = isOptions(options) ? options : {};
  const normalized = normalizeRunOptions(raw, new Set(rt.config.effectiveRules().map((r) => r.id)));
  const { raw: finished, top } = finishRaw({ config: rt.config, engine: rt.engine() }, partials, resultTypes(normalized));
  // Partial results never carry live elements, so with elementRef a top-window node's
  // `element` is null and a frame node has none (api-frames.md, observed).
  const rules = normalized.elementRef !== true ? finished : finished.map((r) => {
    const mark = (ns: RawNode[]): RawNode[] => ns.map((n) => (n.node.fromFrame ? n : { ...n, node: { ...n.node, element: null } }));
    return { ...r, passes: mark(r.passes), incomplete: mark(r.incomplete), violations: mark(r.violations) };
  });
  const env = top?.environmentData ?? environment(rt.win);
  const choice = chooseReporter(rt, normalized);
  return report(rt, rules, choice, { ...normalized, environmentData: env }, env);
}

/** Registers this window's answers to its parent's ping and run request. */
export function answerFrames(rt: Runtime, state: RunState): void {
  rt.comms.on(PING, (_m, respond) => respond({ axe: true }));
  rt.comms.on(START, (m, respond) => {
    const msg = m as StartMessage;
    const run = async (): Promise<(PartialResult | null)[]> => {
      if (state.running) throw new Error(CONCURRENT);
      const prep = prepare(rt, msg.context, isOptions(msg.options) ? msg.options : {}, true);
      state.running = true;
      try {
        const timer = new PhaseTimer(false, rt.log);
        const result = await local(rt, prep, timer, pathFlags(prep.options, null), false);
        const list = await collectFrames(rt.comms, { ...result, partial: plain(result.partial) }, frameWaits(prep.options), prep.options);
        return list;
      } finally {
        state.running = false;
      }
    };
    run().then((list) => respond(list), (e: unknown) => respond(e instanceof Error ? e : new Error(String(e))));
  });
}

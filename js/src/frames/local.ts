// One window's pass (api-run.md lifecycle, steps 2, 4 and 5): the flattened-tree walk, the
// core's rules, rules evaluated in JS, and the frames this window must have tested. Produces a
// partial result; frames are contacted by the caller (messaging mode or the runPartial caller).
import { pack } from '../collector/pack.js';
import { internalsReader, type ElementInternalsEntry } from '../collector/internals.js';
import { collect, type Collected } from '../collector/walk.js';
import { PageHost } from '../host/host.js';
import type { CheckOverride, Config, EffectiveRule } from '../api/config.js';
import type { CoreEvaluated, CoreOptions, CoreOutput, CoreRelated, Engine } from '../api/core-types.js';
import { environment } from '../api/environment.js';
import type { NodeSpec } from '../api/reporter-types.js';
import type { PhaseTimer } from '../api/timer.js';
import { buildTree, type Tree } from '../utils/vnode.js';
import { selectFrames, type FrameItem, type SplitContext } from './context.js';
import { frameSize } from './frame-size.js';
import { frameTestedRule } from './frame-tested.js';
import { fromCore, specOf } from './from-core.js';
import { partialRule, type FrameContext, type PartialResult, type PartialRule } from './types.js';

export interface PathFlags {
  selectors: boolean;
  ancestry: boolean;
  xpath: boolean;
  absolutePaths: boolean;
}

/** What the JS-evaluated rules need of the walk. */
export interface CollectedPass {
  collected: Collected;
  packed: Uint8Array;
  host: PageHost;
  spec: (rows: readonly number[]) => NodeSpec[];
  tree: () => Tree;
}

export interface LocalDeps {
  win: Window;
  config: Config;
  engine: () => Engine;
  /** The externalAPIs element-internals answer, or null to read what the page exposes. */
  internals: readonly ElementInternalsEntry[] | null;
  jsRules: (pass: CollectedPass, rules: readonly EffectiveRule[], core: ReadonlyMap<string, CoreEvaluated[]>, page: boolean) => Promise<PartialRule[]>;
}

export interface FrameTarget {
  element: Element;
  context: FrameContext;
  spec: NodeSpec;
}

export interface FoundFrame {
  row: number;
  element: Element;
  context: FrameContext;
  /** The frame element itself is in context (frame-tested reports on it). */
  whole: boolean;
}

export interface LocalResult {
  partial: PartialResult;
  /** The frames to contact, in document order (none with `iframes: false`). */
  targets: FrameTarget[];
}

export interface LocalRequest {
  split: SplitContext;
  /** This window is the one the run started in (not a frame tested for a parent). */
  initiator: boolean;
  /** Every frame hosting this window is in the focus order. */
  inFocusOrder: boolean;
  /** The frame hosting this window is large enough to show content (frame-size.ts). */
  hostShown: boolean;
  rules: readonly EffectiveRule[];
  /** The run's `checks` option, by check id. */
  checks: ReadonlyMap<string, CheckOverride>;
  flags: PathFlags;
  elementRef: boolean;
  iframes: boolean;
  /** The run's `fast` option, validated (options.ts fastMode). */
  fast: boolean;
}

const isFrame = (n: Node): n is Element =>
  n.nodeType === Node.ELEMENT_NODE && ((n as Element).localName === 'iframe' || (n as Element).localName === 'frame')
  && (n as Element).namespaceURI === 'http://www.w3.org/1999/xhtml';

function rests(doc: Document, items: readonly FrameItem[], el: Element): unknown[] {
  return items.filter((f) => selectFrames(doc, f.frame).includes(el)).map((f) => f.rest);
}

/** `hosted`: this window's own host frames are all in the focus order. */
export function frameContext(el: Element, include: unknown[], exclude: unknown[], whole: boolean, hosted: boolean): FrameContext {
  return {
    include: whole ? [] : include,
    exclude,
    initiator: false,
    focusable: hosted && (el as HTMLElement).tabIndex >= 0,
    size: frameSize(el),
    page: whole,
  };
}

/** Frames to test: frame elements in context and frames a frame selector names, leaving out
 * frames hidden from assistive technology, `aria-hidden` included (their content is not tested
 * and they are not reported: differential cases frames/11, 15, 16). */
export function frameTargets(
  doc: Document, split: SplitContext, c: Collected, hidden: (rows: number[]) => Uint8Array, hosted: boolean,
): FoundFrame[] {
  const out: FoundFrame[] = [];
  c.nodes.forEach((n, row) => {
    if (!isFrame(n)) return;
    const whole = c.tables.nodes.ctx[row] === 1;
    const include = rests(doc, split.frameIncludes, n);
    if (!whole && include.length === 0) return;
    out.push({ row, element: n, context: frameContext(n, include, rests(doc, split.frameExcludes, n), whole, hosted), whole });
  });
  if (out.length === 0) return out;
  const h = hidden(out.map((f) => f.row));
  return out.filter((_, i) => h[i] === 0);
}

export async function localPass(deps: LocalDeps, req: LocalRequest, timer: PhaseTimer): Promise<LocalResult> {
  const doc = deps.win.document;
  const collected = timer.phase('collect', () => collect(doc, req.split.resolved.sets, internalsReader(doc, deps.internals)));
  const packed = pack(collected.tables, collected.strings);
  const host = new PageHost(deps.win, collected.nodes, collected.rows);
  const engine = deps.engine();
  const specCtx = { nodes: collected.nodes, noHtml: deps.config.noHtml, elementRef: req.elementRef, sources: new Map<Node, string>() };
  const spec = (rows: readonly number[]): NodeSpec[] => {
    if (rows.length === 0) return [];
    const out = JSON.parse(engine.paths(packed, JSON.stringify(req.flags), Uint32Array.from(rows))) as CoreRelated[];
    return out.map((r) => specOf(specCtx, r));
  };
  let tree: Tree | null = null;
  const pass: CollectedPass = {
    collected, packed, host, spec,
    tree: () => (tree ??= buildTree(collected, doc.documentElement)),
  };
  const toCore = req.rules.filter((r) => r.builtin !== null && r.layer !== 'api');
  const core: CoreOptions = {
    rules: toCore.map((r) => {
      if (r.impact === null) throw new Error(`glance: built-in rule ${r.id} without an impact`);
      return { id: r.id, impact: r.impact, reviewOnFail: r.reviewOnFail, raw: true };
    }),
    checks: Object.fromEntries(toCore.flatMap((r) => (r.builtin?.checks ?? []).map((c) => [c.id, deps.config.checkSettings(c.id, req.checks.get(c.id))]))),
    page: req.split.resolved.page,
    initiator: req.initiator,
    inFocusOrder: req.inFocusOrder,
    hostShown: req.hostShown,
    ...req.flags,
    resultTypes: null,
    fast: req.fast,
  };
  const out = timer.phase('evaluate', () => JSON.parse(engine.run(packed, JSON.stringify(core), host)) as CoreOutput);
  const ran = new Map(out.rules.map((r) => [r.id, r]));
  const evaluated = new Map(out.rules.flatMap((r) => (r.evaluated === undefined ? [] : [[r.id, r.evaluated] as const])));
  const jsRules = req.rules.filter((r) => r.layer === 'js' && (r.builtin === null || evaluated.has(r.id)));
  const fromJs = new Map((await deps.jsRules(pass, jsRules, evaluated, req.split.resolved.page)).map((r) => [r.id, r]));

  const found = frameTargets(doc, req.split, collected, (rows) => engine.hiddenForAt(packed, Uint32Array.from(rows), host), req.inFocusOrder);
  const specs = spec(found.map((f) => f.row));
  const all: FrameTarget[] = found.map((f, i) => ({ element: f.element, context: f.context, spec: specs[i] as NodeSpec }));
  const inContext = all.filter((_, i) => found[i]?.whole === true);
  const results: PartialRule[] = [];
  for (const r of req.rules) {
    if (r.layer === 'api') {
      results.push(frameTestedRule(r, inContext));
      continue;
    }
    const core = ran.get(r.id);
    const got = fromJs.get(r.id) ?? (core === undefined ? undefined : fromCore(specCtx, core));
    if (got !== undefined) results.push(got);
    else if (r.topWindowOnly && !req.initiator) results.push(partialRule(r.id, r.pageLevel, []));
  }
  const tested = req.iframes ? all : [];
  const partial: PartialResult = { results, frames: tested.map((t) => t.spec), environmentData: environment(deps.win) };
  return { partial, targets: tested };
}

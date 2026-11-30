// Splits a context (docs/spec/options-context.md) into the part this document resolves and the
// parts addressed to its frames. The single-document part goes to the collector's
// resolveContext unchanged, so it never sees a frame selector.
import { NO_INCLUDE, isNodeLike, resolveContext, type ResolvedContext } from '../collector/context.js';
import { shadowSelectAll } from '../utils/shadow-select.js';

const SEE = '\nSee: https://github.com/dequelabs/axe-core/blob/master/doc/context.md';
const FROM_FRAMES_SAME_OBJECT =
  `Invalid context; fromFrames must be used inside include or exclude. It should not be on the same object.${SEE}`;

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj =>
  typeof x === 'object' && x !== null && !Array.isArray(x) && !isNodeLike(x);
const isNodeList = (x: unknown): x is NodeList =>
  typeof x === 'object' && x !== null && Object.prototype.toString.call(x) === '[object NodeList]';

/** A selector addressed to frames: the frame selector, and what is left for inside the frame. */
export interface FrameItem {
  frame: unknown;
  /** The context item for the frame's document, as an unlabelled frame-selector array. */
  rest: unknown[];
}

export interface SplitContext {
  resolved: ResolvedContext;
  frameIncludes: FrameItem[];
  frameExcludes: FrameItem[];
}

function listOf(x: unknown): unknown[] {
  if (x === undefined) return [];
  if (isNodeList(x)) return Array.from(x);
  if (Array.isArray(x)) return x;
  return [x];
}

function lists(context: unknown, doc: Document): { include: unknown[]; exclude: unknown[] } {
  if (context === undefined || context === doc) return { include: [], exclude: [] };
  if (isObj(context)) {
    if ('fromFrames' in context && ('include' in context || 'exclude' in context)) {
      throw new Error(FROM_FRAMES_SAME_OBJECT);
    }
    const explicit = 'include' in context || 'exclude' in context;
    return explicit
      ? { include: listOf(context.include), exclude: listOf(context.exclude) }
      : { include: [context], exclude: [] };
  }
  return { include: listOf(context), exclude: [] };
}

/** The frame part of an item, or null when the item selects in this document. */
function frameItem(item: unknown): FrameItem | null {
  const path = Array.isArray(item) ? item : isObj(item) && 'fromFrames' in item ? listOf(item.fromFrames) : null;
  if (path === null || path.length < 2) return null;
  return { frame: path[0], rest: path.slice(1) };
}

function split(items: unknown[]): { local: unknown[]; frames: FrameItem[] } {
  const local: unknown[] = [];
  const frames: FrameItem[] = [];
  for (const it of items) {
    const f = frameItem(it);
    if (f === null) local.push(it);
    else frames.push(f);
  }
  return { local, frames };
}

/** Frame elements `sel` selects (a string, a shadow array or a `fromShadowDom` object). */
export function selectFrames(doc: Document, sel: unknown): Element[] {
  const path = isObj(sel) && Array.isArray(sel.fromShadowDom) ? sel.fromShadowDom : sel;
  return shadowSelectAll(doc, path).filter((e) => e.localName === 'iframe' || e.localName === 'frame');
}

/** Nothing of this document is included: only frames are. */
function framesOnly(exclude: unknown[], doc: Document): ResolvedContext {
  return { sets: { include: new Set(), exclude: resolveContext({ exclude }, doc).sets.exclude }, page: false };
}

export function splitContext(context: unknown, doc: Document): SplitContext {
  const { include, exclude } = lists(context, doc);
  const inc = split(include);
  const exc = split(exclude);
  const framesFound = inc.frames.some((f) => selectFrames(doc, f.frame).length > 0);
  let resolved: ResolvedContext;
  if (inc.local.length === 0 && inc.frames.length > 0) {
    if (!framesFound) throw new Error(NO_INCLUDE);
    resolved = framesOnly(exc.local, doc);
  } else {
    try {
      resolved = resolveContext({ include: inc.local, exclude: exc.local }, doc);
    } catch (e) {
      if (!(e instanceof Error && e.message === NO_INCLUDE && framesFound)) throw e;
      resolved = framesOnly(exc.local, doc);
    }
  }
  return { resolved, frameIncludes: inc.frames, frameExcludes: exc.frames };
}

/** A context a parent derived for this frame (getFrameContexts) says `initiator: false`. */
export function isFrameContext(context: unknown): boolean {
  return typeof context === 'object' && context !== null && (context as { initiator?: unknown }).initiator === false;
}

/** Whether every frame hosting the window `context` was made for is in the focus order: a frame
 * context's `focusable` (which already folds in the hosts above it); true for any other context. */
export function hostsInFocusOrder(context: unknown): boolean {
  if (!isFrameContext(context)) return true;
  const f = (context as { focusable?: unknown }).focusable;
  if (typeof f !== 'boolean') throw new TypeError('glance: a frame context without a boolean focusable');
  return f;
}

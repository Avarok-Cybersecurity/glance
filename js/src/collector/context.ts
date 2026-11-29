// Resolves the context argument (docs/spec/options-context.md) to include and exclude node sets
// with the browser's querySelectorAll, so the core never needs a selector engine to decide scope.
import type { ContextSets } from './walk.js';

const SEE = '\nSee: https://github.com/dequelabs/axe-core/blob/master/doc/context.md';
export const NO_INCLUDE = 'No elements found for include in page Context';
const FROM_FRAMES_SAME_OBJECT =
  `Invalid context; fromFrames must be used inside include or exclude. It should not be on the same object.${SEE}`;
const SHADOW_IN_FRAME = `Invalid context; shadow selector must be inside fromFrame instead${SEE}`;
// Frame selectors are split off by js/src/frames/context.ts before this resolver runs.
const FRAME_PATH_HERE = 'glance: a frame selector reached the single-document context resolver';

export interface ResolvedContext {
  sets: ContextSets;
  /** The include list is the whole document, so page-level rules run. */
  page: boolean;
}

type Obj = Record<string, unknown>;

export const isNodeLike = (x: unknown): x is Node =>
  typeof x === 'object' && x !== null && typeof (x as { nodeType?: unknown }).nodeType === 'number';

const isNodeList = (x: unknown): x is NodeList =>
  typeof x === 'object' && x !== null && Object.prototype.toString.call(x) === '[object NodeList]';

const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);

export const CONTEXT_KEYS = ['include', 'exclude', 'fromFrames', 'fromShadowDom'] as const;

/** A context argument rather than an options object (api-run.md, argument disambiguation). */
export function isContextSpec(x: unknown): boolean {
  if (typeof x === 'string' || Array.isArray(x) || isNodeLike(x) || isNodeList(x)) return true;
  return isObj(x) && CONTEXT_KEYS.some((k) => k in x);
}

function items(x: unknown): unknown[] {
  if (x === undefined) return [];
  if (isNodeList(x)) return Array.from(x);
  if (Array.isArray(x)) return x;
  return [x];
}

function shadowSelectAll(doc: Document, path: readonly unknown[]): Node[] {
  if (path.some((p) => isObj(p) && 'fromFrames' in p)) throw new Error(SHADOW_IN_FRAME);
  let scopes: ParentNode[] = [doc];
  path.forEach((sel, i) => {
    const found = scopes.flatMap((s) => Array.from(s.querySelectorAll(String(sel))));
    scopes = i === path.length - 1 ? found : found.flatMap((h) => (h.shadowRoot === null ? [] : [h.shadowRoot]));
  });
  return scopes as Node[];
}

function selectorLevel(doc: Document, level: unknown): Node[] {
  if (Array.isArray(level)) return shadowSelectAll(doc, level);
  if (isObj(level) && Array.isArray(level.fromShadowDom)) return shadowSelectAll(doc, level.fromShadowDom);
  return Array.from(doc.querySelectorAll(String(level)));
}

function resolveItem(doc: Document, item: unknown): Node[] {
  if (isNodeLike(item)) return item === doc || (item.isConnected && item.ownerDocument === doc) ? [item] : [];
  if (typeof item === 'string') return Array.from(doc.querySelectorAll(item));
  if (Array.isArray(item)) {
    if (item.length > 1) throw new TypeError(FRAME_PATH_HERE);
    return item.length === 0 ? [] : selectorLevel(doc, item[0]);
  }
  if (isObj(item) && 'fromShadowDom' in item) return selectorLevel(doc, item);
  if (isObj(item) && 'fromFrames' in item) {
    const frames = items(item.fromFrames);
    if (frames.length > 1) throw new TypeError(FRAME_PATH_HERE);
    return frames.length === 0 ? [] : selectorLevel(doc, frames[0]);
  }
  // A plain object in a list tested the whole document in the reference (options-context.md).
  return [doc];
}

export function resolveContext(context: unknown, doc: Document): ResolvedContext {
  let include: unknown[];
  let exclude: unknown[] = [];
  if (context === undefined || context === doc) {
    include = [];
  } else if (isObj(context) && !isNodeLike(context) && !isNodeList(context)) {
    if ('fromFrames' in context && ('include' in context || 'exclude' in context)) {
      throw new Error(FROM_FRAMES_SAME_OBJECT);
    }
    const explicit = 'include' in context || 'exclude' in context;
    include = explicit ? items(context.include) : [context];
    exclude = explicit ? items(context.exclude) : [];
  } else {
    include = items(context);
  }
  const includeNodes = include.flatMap((i) => resolveItem(doc, i));
  if (include.length > 0 && includeNodes.length === 0) throw new Error(NO_INCLUDE);
  const page = include.length === 0 || includeNodes.includes(doc);
  const sets: ContextSets = {
    include: new Set(page ? [doc, ...includeNodes] : includeNodes),
    exclude: new Set(exclude.flatMap((e) => resolveItem(doc, e))),
  };
  return { sets, page };
}

// The isContext* and isLabelled* predicates of axe.utils (api-utils.md).
import { isContextSpec, isNodeLike } from '../collector/context.js';

const isObj = (x: unknown): x is Record<string, unknown> =>
  typeof x === 'object' && x !== null && !Array.isArray(x) && !isNodeLike(x);

export { isContextSpec };

export function isContextObject(x: unknown): boolean {
  return isObj(x) && ('include' in x || 'exclude' in x);
}

export function isLabelledFramesSelector(x: unknown): boolean {
  return isObj(x) && 'fromFrames' in x;
}

export function isLabelledShadowDomSelector(x: unknown): boolean {
  return isObj(x) && 'fromShadowDom' in x;
}

/** A selector, a labelled selector, a node, or a legacy selector array: one context item. */
export function isContextProp(x: unknown): boolean {
  if (typeof x === 'string' || isNodeLike(x) || Array.isArray(x)) return true;
  if (Object.prototype.toString.call(x) === '[object NodeList]') return true;
  return isLabelledFramesSelector(x) || isLabelledShadowDomSelector(x);
}

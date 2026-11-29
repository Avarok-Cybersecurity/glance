// Runs one check whose evaluate is a JS function (api-configure.md, checks): `this.data`,
// `this.relatedNodes` and `this.async` as documented; the value is true, false or undefined.
import type { VirtualNode } from '../utils/vnode.js';
import type { CheckContext, EvaluateFn } from './custom-types.js';

export interface JsCheckValue {
  result: boolean | null;
  data: unknown;
  related: Element[];
}

const asResult = (v: unknown): boolean | null => (v === undefined ? null : Boolean(v));

function elements(nodes: unknown): Element[] {
  if (nodes === null || nodes === undefined) return [];
  const list: unknown[] = typeof (nodes as { length?: unknown }).length === 'number'
    ? Array.from(nodes as ArrayLike<unknown>)
    : [nodes];
  return list.flatMap((n) => {
    const actual = n instanceof Object && 'actualNode' in n ? (n as { actualNode: unknown }).actualNode : n;
    return typeof actual === 'object' && actual !== null && (actual as Node).nodeType === 1 ? [actual as Element] : [];
  });
}

export async function evaluateJsCheck(
  fn: EvaluateFn, node: Element, options: unknown, vnode: VirtualNode,
): Promise<JsCheckValue> {
  let data: unknown = null;
  let related: Element[] = [];
  let pending: Promise<unknown> | null = null;
  const ctx: CheckContext = {
    data: (v: unknown): void => { data = v; },
    relatedNodes: (nodes: unknown): void => { related = elements(nodes); },
    async: (): ((result: unknown) => void) => {
      let done: (result: unknown) => void = () => undefined;
      pending = new Promise<unknown>((resolve) => { done = resolve; });
      return (result: unknown): void => done(result);
    },
  };
  const returned = fn.call(ctx, node, options, vnode);
  const value = pending === null ? returned : await (pending as Promise<unknown>);
  return { result: asResult(value), data, related };
}

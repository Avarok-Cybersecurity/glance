// axe.utils (api-utils.md): the documented members only.
import type { Config } from '../api/config.js';
import type { Engine } from '../api/core-types.js';
import type { ElementInternalsEntry } from '../collector/internals.js';
import { normalizeRunOptions, type RunOptions } from '../api/options.js';
import { getElementSource } from '../api/source.js';
import type { FrameComms } from '../frames/comms.js';
import { getFrameContexts } from '../frames/frame-contexts.js';
import {
  isContextObject, isContextProp, isContextSpec, isLabelledFramesSelector, isLabelledShadowDomSelector,
} from './context-preds.js';
import { makeDqElement } from './dq-element.js';
import { RuleError, serializeError } from './errors.js';
import { queue } from './queue.js';
import { getRule } from './rule-info.js';
import { querySelectorAll } from './selector.js';
import { shadowSelect, shadowSelectAll } from './shadow-select.js';
import type { TreeState } from './tree-state.js';
import { uuid } from './uuid.js';
import type { VirtualNode } from './vnode.js';

export interface UtilsDeps {
  config: Config;
  tree: TreeState;
  engine: () => Engine;
  win: () => Window;
  comms: FrameComms | null;
  /** The externalAPIs element-internals answer, or null. */
  internals: () => readonly ElementInternalsEntry[] | null;
}

export function makeUtils(d: UtilsDeps) {
  const { DqElement, nodeSerializer } = makeDqElement(d.tree, d.engine, () => d.config.noHtml);
  const ids = (): Set<string> => new Set(d.config.effectiveRules().map((r) => r.id));
  return {
    getElementSource,
    isContextSpec,
    isContextObject,
    isContextProp,
    isLabelledFramesSelector,
    isLabelledShadowDomSelector,
    normalizeRunOptions: (o: RunOptions): RunOptions => normalizeRunOptions(o, ids()),
    shadowSelect: (sel: unknown): Element | null => shadowSelect(d.win().document, sel),
    shadowSelectAll: (sel: unknown): Element[] => shadowSelectAll(d.win().document, sel),
    getStandards: (): unknown => JSON.parse(d.engine().standards()),
    getFrameContexts: (context?: unknown, options?: unknown) =>
      getFrameContexts(d.win(), d.engine(), d.internals(), context, options),
    uuid,
    serializeError,
    RuleError,
    DqElement,
    nodeSerializer,
    getFlattenedTree: (node?: Node): VirtualNode[] => d.tree.flattened(node),
    getNodeFromTree: (a: unknown, b?: unknown): VirtualNode | null => d.tree.nodeFromTree(a, b),
    querySelectorAll(vNode: unknown, selector: string): VirtualNode[] {
      if (d.tree.current === null || typeof vNode !== 'object' || vNode === null || !('children' in vNode)) {
        throw new TypeError('glance: querySelectorAll needs a virtual node of the tree axe.setup built');
      }
      return querySelectorAll(vNode as VirtualNode, selector);
    },
    getRule: (id: string) => getRule(d.config, id),
    queue,
    sendCommandToFrame(frame: Element, data: { command?: string }, callback: (r: unknown) => void, reject?: (e: unknown) => void): void {
      const w = (frame as HTMLIFrameElement).contentWindow;
      if (d.comms === null || w === null || typeof data.command !== 'string') {
        callback(null);
        return;
      }
      d.comms.request(w, data.command, data, 60000).then(
        (r) => callback(typeof r === 'symbol' ? null : r),
        (e: unknown) => (reject === undefined ? callback(null) : reject(e)),
      );
    },
    toArray: <T>(list: ArrayLike<T>): T[] => Array.prototype.slice.call(list) as T[],
  };
}

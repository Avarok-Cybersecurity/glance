// axe.utils.getFrameContexts (api-frames.md): the in-context frames of this window, each with
// its ancestry selector and the part of the context that applies inside it.
import { pack } from '../collector/pack.js';
import { internalsReader, type ElementInternalsEntry } from '../collector/internals.js';
import { collect } from '../collector/walk.js';
import { PageHost } from '../host/host.js';
import type { CoreRelated, Engine } from '../api/core-types.js';
import type { SelectorPath } from '../api/reporter-types.js';
import { hostsInFocusOrder, splitContext } from './context.js';
import { frameTargets } from './local.js';
import type { FrameContext } from './types.js';

export interface FrameContextEntry {
  frameSelector: SelectorPath;
  frameContext: FrameContext;
}

export function getFrameContexts(
  win: Window, engine: Engine, internals: readonly ElementInternalsEntry[] | null, context: unknown, options: unknown,
): FrameContextEntry[] {
  if (typeof options === 'object' && options !== null && (options as { iframes?: unknown }).iframes === false) return [];
  const doc = win.document;
  const split = splitContext(context ?? doc, doc);
  const collected = collect(doc, split.resolved.sets, internalsReader(doc, internals));
  const packed = pack(collected.tables, collected.strings);
  const host = new PageHost(win, collected.nodes, collected.rows);
  const targets = frameTargets(doc, split, collected, (rows) => engine.hiddenForAt(packed, Uint32Array.from(rows), host), hostsInFocusOrder(context));
  if (targets.length === 0) return [];
  const flags = { selectors: false, ancestry: true, xpath: false, absolutePaths: false };
  const paths = JSON.parse(engine.paths(packed, JSON.stringify(flags), Uint32Array.from(targets.map((t) => t.row)))) as CoreRelated[];
  return targets.map((t, i) => {
    const level = paths[i]?.ancestry?.[0];
    if (level === undefined) throw new Error('glance: no ancestry for a frame');
    return { frameSelector: level, frameContext: t.context };
  });
}

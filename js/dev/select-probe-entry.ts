// Dev-only bundle entry (conformance/selectors/probe.mjs): the collector's tables and strings,
// plus row -> probe id, read from the `__pid` expando the probe planted on every element. An
// expando, not an attribute, so the page the selectors describe is unchanged. Never in dist/.
import { resolveContext } from '../src/collector/context.js';
import { internalsReader } from '../src/collector/internals.js';
import { collect } from '../src/collector/walk.js';

interface Probed { __pid?: number }

(window as unknown as { __glanceSelectProbe: () => unknown }).__glanceSelectProbe = (): unknown => {
  const ctx = resolveContext(document, document);
  const c = collect(document, ctx.sets, internalsReader(document, null));
  const pids = c.nodes.map((n) => (n as unknown as Probed).__pid ?? -1);
  return { strings: c.strings, tables: c.tables, pids };
};

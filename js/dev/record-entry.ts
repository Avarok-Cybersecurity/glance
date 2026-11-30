// Dev-only bundle entry (scripts/record-snapshot.mjs): exposes the recorder on the page. Never
// part of dist/glance.js.
import { PageHost } from '../src/host/host.js';
import { resolveContext } from '../src/collector/context.js';
import { record } from '../src/collector/record.js';
import { internalsReader } from '../src/collector/internals.js';
import { collect } from '../src/collector/walk.js';

(window as unknown as { __glanceRecord: () => string }).__glanceRecord = (): string => {
  const ctx = resolveContext(document, document);
  const c = collect(document, ctx.sets, internalsReader(document, null));
  return JSON.stringify(record(c, new PageHost(window, c.nodes, c.rows)), null, 0);
};

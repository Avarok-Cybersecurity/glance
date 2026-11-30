// Dev-only bundle entry (js/test/browser/walk-roots.test.ts): each snapshot row's recorded root
// beside the root getRootNode() gives, so the walk's root bookkeeping is checked against the DOM.
// Never part of dist/glance.js.
import { resolveContext } from '../src/collector/context.js';
import { internalsReader } from '../src/collector/internals.js';
import { collect } from '../src/collector/walk.js';

(window as unknown as { __glanceRoots: () => { got: number[]; want: number[] } }).__glanceRoots = () => {
  const c = collect(document, resolveContext(document, document).sets, internalsReader(document, null));
  const hosts = c.tables.roots.host;
  const want = c.nodes.map((n) => {
    const r = n.getRootNode();
    if (r === document) return 0;
    if (!(r instanceof ShadowRoot)) throw new Error('walk-roots: a node outside the document and its shadow roots');
    const hostRow = c.rows.get(r.host);
    const id = hosts.findIndex((h) => h === hostRow);
    if (hostRow === undefined || id < 0) throw new Error('walk-roots: a shadow root whose host is not a row');
    return id;
  });
  return { got: [...c.tables.nodes.root], want };
};

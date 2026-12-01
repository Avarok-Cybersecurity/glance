// Dev-only bundle entry (js/test/browser/pseudo-owners.test.ts): the host's pseudo-owner answer
// beside the truth, each element whose ::before or ::after computes to position absolute or
// fixed. Never part of dist/glance.js.
import { resolveContext } from '../src/collector/context.js';
import { internalsReader } from '../src/collector/internals.js';
import { collect } from '../src/collector/walk.js';
import { pseudoOwners } from '../src/host/pseudo-owners.js';

interface Answer { owners: number[] | null; positioned: number[]; elements: number }

(window as unknown as { __glanceOwners: () => Answer }).__glanceOwners = (): Answer => {
  const c = collect(document, resolveContext(document, document).sets, internalsReader(document, null));
  const owners = pseudoOwners(document, c.nodes, c.rows);
  const positioned: number[] = [];
  let elements = 0;
  c.nodes.forEach((n, row) => {
    if (n.nodeType !== Node.ELEMENT_NODE) return;
    elements++;
    const abs = ['::before', '::after'].some((p) => /^(absolute|fixed)$/.test(getComputedStyle(n as Element, p).position));
    if (abs) positioned.push(row);
  });
  return { owners: owners === null ? null : [...owners], positioned, elements };
};

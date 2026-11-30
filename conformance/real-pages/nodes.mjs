// Per-node comparison of two whole-page results objects: every rule's nodes are keyed by their
// target, so a node that one engine reports under a different outcome, or not at all, is named
// rather than lost in a count. Pure: results in, report lines out. Node fields are compared with
// the differential's own field rules (compare.mjs), so the two harnesses agree on "agrees".
import { diff } from '../differential/compare.mjs';

export const GROUPS = ['passes', 'violations', 'incomplete', 'inapplicable'];

const keyOf = (node) => JSON.stringify(node.target);

/** rule id -> { groups: Map(group -> rule entry), nodes: Map(target key -> [{ group, node }]) }
 * for one results object. A rule appears in every group one of its nodes landed in. */
export function index(results) {
  const out = new Map();
  for (const group of GROUPS) {
    for (const rule of results[group] ?? []) {
      const entry = out.get(rule.id) ?? { groups: new Map(), nodes: new Map() };
      entry.groups.set(group, rule);
      for (const node of rule.nodes ?? []) {
        const k = keyOf(node);
        entry.nodes.set(k, [...(entry.nodes.get(k) ?? []), { group, node }]);
      }
      out.set(rule.id, entry);
    }
  }
  return out;
}

/** The rule-level fields (everything but the nodes), compared as the differential compares them. */
const ruleLevel = (r) => ({ ...r, nodes: undefined });
const tally = (e) => [...e.groups].map(([g, r]) => `${g} ${r.nodes.length}`).join(', ');

/** One rule's disagreement, or undefined when the rule agrees node for node. */
export function compareRule(id, ref, ours) {
  if (ref === undefined || ours === undefined) {
    return { id, lines: [`only in ${ref === undefined ? 'glance' : 'reference'}`] };
  }
  const lines = [];
  const groups = (e) => [...e.groups.keys()].join();
  if (groups(ref) !== groups(ours)) lines.push(`groups: reference [${groups(ref)}], glance [${groups(ours)}]`);
  for (const [g, r] of ref.groups) {
    const o = ours.groups.get(g);
    if (o !== undefined) lines.push(...diff(ruleLevel(r), ruleLevel(o)).map((l) => `${g} ${l}`));
  }
  const keys = new Set([...ref.nodes.keys(), ...ours.nodes.keys()]);
  let onlyRef = 0;
  let onlyOurs = 0;
  for (const k of keys) {
    const a = ref.nodes.get(k) ?? [];
    const b = ours.nodes.get(k) ?? [];
    if (a.length > b.length) onlyRef += a.length - b.length;
    if (b.length > a.length) onlyOurs += b.length - a.length;
    const where = (xs) => xs.map((x) => x.group).join() || 'none';
    if (where(a) !== where(b)) {
      lines.push(`node ${k}: reference ${where(a)}, glance ${where(b)}`);
      continue;
    }
    for (let i = 0; i < a.length; i++) lines.push(...diff(a[i].node, b[i].node).map((l) => `node ${k} ${l}`));
  }
  if (lines.length === 0) return undefined;
  return { id, counts: `reference ${tally(ref)}; glance ${tally(ours)}`, onlyRef, onlyOurs, lines };
}

/** Every disagreeing rule between two results objects, in rule-id order. */
export function compareResults(reference, glance, rules) {
  const a = index(reference);
  const b = index(glance);
  const ids = [...new Set([...a.keys(), ...b.keys()])].filter((id) => rules === undefined || rules.has(id)).sort();
  return ids.map((id) => compareRule(id, a.get(id), b.get(id))).filter((x) => x !== undefined);
}

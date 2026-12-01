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

const messageKey = (node) => [...(node.any ?? []), ...(node.all ?? []), ...(node.none ?? [])].map((c) => c.data?.messageKey).find((k) => k !== undefined);
const outcome = (xs) => (xs.length === 0 ? 'none' : xs.map(({ group, node }) => (group === 'passes' || messageKey(node) === undefined ? group : `${group} ${messageKey(node)}`)).join('+'));
const checkIds = (xs) => xs.flatMap(({ node }) => [...(node.any ?? []), ...(node.all ?? []), ...(node.none ?? [])].map((c) => c.id)).join(',');

/** What kind of difference one node shows: its two outcomes (group, plus the first message key
 * of an undecided or failed node), else the checks each lists, else just its fields. */
export function kindOf(a, b) {
  const [oa, ob] = [outcome(a), outcome(b)];
  if (oa !== ob) return `${oa} / ${ob}`;
  const [ca, cb] = [checkIds(a), checkIds(b)];
  return ca !== cb ? `${oa}, checks ${ca} / ${cb}` : `${oa}, node fields`;
}

/** Every differing node, tallied by rule and kind (kindOf); a rule whose only difference is a
 * rule-level field counts once as `rule fields`. Sorted by rule, then kind. */
export function kinds(reference, glance, rules) {
  const a = index(reference);
  const b = index(glance);
  const counts = new Map();
  const add = (rule, kind) => counts.set(`${rule}\u0000${kind}`, (counts.get(`${rule}\u0000${kind}`) ?? 0) + 1);
  for (const id of new Set([...a.keys(), ...b.keys()])) {
    if (rules !== undefined && !rules.has(id)) continue;
    const [ra, rb] = [a.get(id), b.get(id)];
    if (compareRule(id, ra, rb) === undefined) continue;
    let nodes = 0;
    for (const k of new Set([...(ra?.nodes.keys() ?? []), ...(rb?.nodes.keys() ?? [])])) {
      const [x, y] = [ra?.nodes.get(k) ?? [], rb?.nodes.get(k) ?? []];
      const same = outcome(x) === outcome(y) && x.every((n, i) => diff(n.node, y[i].node).length === 0);
      if (!same) {
        add(id, kindOf(x, y));
        nodes++;
      }
    }
    if (nodes === 0) add(id, 'rule fields');
  }
  return [...counts].map(([k, count]) => {
    const [rule, kind] = k.split('\u0000');
    return { rule, kind, count };
  }).sort((x, y) => x.rule.localeCompare(y.rule) || x.kind.localeCompare(y.kind));
}

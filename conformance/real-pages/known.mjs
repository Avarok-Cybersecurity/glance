// The known differences of the real-page comparison (conformance/real-pages/known.json): per page
// and rule, each kind of node difference (nodes.mjs kindOf) with the number of nodes showing it.
// Pure. A listed kind at its listed count is allowed; anything else fails: a kind not listed, a
// count that changed, or a listed kind that no longer occurs on a page that ran.

const label = (e) => `${e.page} ${e.rule} "${e.kind}"`;
const nodes = (n) => `${n} node${n === 1 ? '' : 's'}`;

/** Failure lines for `found` ({page, rule, kind, count}) against `known`, over `pages` and,
 * when given, only `rules`. */
export function judge(found, known, pages, rules) {
  const inScope = (e) => pages.includes(e.page) && (rules === undefined || rules.has(e.rule));
  const listed = new Map(known.filter(inScope).map((e) => [label(e), e]));
  const out = [];
  for (const f of found.filter(inScope)) {
    const k = listed.get(label(f));
    if (k === undefined) out.push(`${label(f)}: ${nodes(f.count)}, not in known.json`);
    else if (k.count !== f.count) out.push(`${label(f)}: ${nodes(f.count)}, known.json lists ${k.count}`);
    listed.delete(label(f));
  }
  for (const k of listed.values()) out.push(`${label(k)}: listed in known.json but agrees now`);
  return out.sort();
}

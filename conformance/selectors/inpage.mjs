// Functions evaluated inside the probe's pages. Each is passed to page.evaluate, so it must be
// self-contained.

/** Replaces the body's children with the generated tree (gen.mjs). */
export function buildTree(tree) {
  const SVG = 'http://www.w3.org/2000/svg';
  const make = (n) => {
    const el = n.svg ? document.createElementNS(SVG, n.tag) : document.createElement(n.tag);
    for (const [k, v] of n.attrs) el.setAttribute(k, v);
    for (const c of n.children) el.appendChild(make(c));
    if (n.shadow) {
      const root = el.attachShadow({ mode: 'open' });
      for (const c of n.shadow) root.appendChild(make(c));
    }
    return el;
  };
  document.body.replaceChildren(...tree.map(make));
}

/** Plants `__pid` (an expando, not an attribute) on every element, open shadow roots included,
 *  in a depth-first order both engines' pages share. Returns the count. */
export function plantIds() {
  let k = 0;
  const visit = (el) => {
    el.__pid = k++;
    if (el.shadowRoot) for (const c of el.shadowRoot.children) visit(c);
    for (const c of el.children) visit(c);
  };
  visit(document.documentElement);
  return k;
}

/** Configures, on the reference only, a rule reporting every element through a check that
 *  always passes and returns the planted id as its data; then runs it twice. */
export async function referenceTargets() {
  const axe = window.axe;
  axe.configure({
    checks: [{ id: 'probe-pass', evaluate(node) { this.data(node.__pid ?? -1); return true; } }],
    rules: [{ id: 'probe-all', selector: '*', excludeHidden: false, any: ['probe-pass'] }],
  });
  const only = { runOnly: { type: 'rule', values: ['probe-all'] }, resultTypes: ['passes'] };
  const plain = await axe.run(document, { ...only, ancestry: true, xpath: true });
  const abs = await axe.run(document, { ...only, absolutePaths: true });
  const out = {};
  const pidOf = (n) => n.any[0].data;
  for (const n of plain.passes[0]?.nodes ?? []) {
    out[pidOf(n)] = { target: n.target, ancestry: n.ancestry, xpath: n.xpath };
  }
  for (const n of abs.passes[0]?.nodes ?? []) {
    if (out[pidOf(n)]) out[pidOf(n)].absolute = n.target;
  }
  return out;
}

/** The opening tag of the element with this probe id, for reports. */
export function describe(pid) {
  let found = null;
  const visit = (el) => {
    if (found) return;
    if (el.__pid === pid) { found = el; return; }
    if (el.shadowRoot) for (const c of el.shadowRoot.children) visit(c);
    for (const c of el.children) visit(c);
  };
  visit(document.documentElement);
  if (!found) return null;
  const html = found.outerHTML;
  const open = html.slice(0, html.indexOf('>') + 1);
  return open.length > 160 ? `${open.slice(0, 157)}...` : open;
}

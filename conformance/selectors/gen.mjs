// Random page trees for the selector probe: tags, unique and duplicate ids, common and rare
// classes, many attribute names, repeated siblings and open shadow roots. Seeded, so a page is
// reproducible from its seed. A tree node is { tag, svg?, attrs: [[name, value]], children,
// shadow? }; build.mjs turns it into DOM.

export function rng(seed) {
  let s = seed >>> 0 || 1;
  const next = () => {
    s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0;
    return s / 4294967296;
  };
  const int = (n) => Math.floor(next() * n);
  return { next, int, pick: (xs) => xs[int(xs.length)], chance: (p) => next() < p };
}

const TAGS = ['div', 'div', 'div', 'span', 'span', 'p', 'a', 'img', 'button', 'input', 'ul', 'li',
  'section', 'article', 'label', 'h2', 'em', 'strong', 'nav', 'form', 'x-card', 'my-el', 'i', 'b'];
const LONG = 'Expand all collapsible elements on the current page';
const LEAF = new Set(['img', 'input']);
const COMMON_CLASSES = ['c', 'item', 'row', 'btn', 'col'];
const ATTRS = {
  type: ['text', 'checkbox', 'button', 'submit'],
  name: ['first', 'q', 'email', 'first'],
  role: ['button', 'img', 'none', 'tab', 'dialog', 'presentation', 'link'],
  title: ['Tip', 'x', 'More info'],
  alt: ['', 'x', 'd', 'Logo'],
  lang: ['en', 'fr', 'de'],
  'aria-label': ['x', 'Close', 'Menu', ''],
  'aria-hidden': ['true', 'false'],
  'aria-labelledby': ['l1', 'l2'],
  'data-role': ['img', 'none', 'x'],
  'data-name': ['In', 'Out', 'x', ''],
  'data-foo': ['1', '2'],
  'data-testid': ['t1', 't2', 't3'],
  href: ['/one', '/x/two', 'https://ex.com/p?q=1#h', '#frag', '', '/a/b/', 'page.html', '/one'],
  src: ['/i/a.png', 'x.png', 'data:image/png;base64,AAAA', 'b.png?v=2', '/i/'],
  for: ['zz', 'first'],
  disabled: [''],
  value: ['a', 'Go', ''],
  placeholder: ['Search', 'Name'],
  tabindex: ['0', '-1', '1'],
  style: ['color:red', 'display:block'],
  hidden: [''],
  'aria-describedby': ['d1'],
  width: ['10', '20'],
  rel: ['nofollow', 'noopener'],
  target: ['_blank'],
  'aria-expanded': ['true', 'false'],
  'aria-pressed': ['true'],
  'aria-current': ['page'],
  checked: [''],
  'xlink:href': ['#a'],
  'data-long': [LONG, LONG.slice(0, 30), LONG.slice(0, 31)],
  'data-url': ['/one'],
  'aria-controls': ['uid_lu5to87dog', 'x'],
};
const MORE_URLS = ['/en-US/docs/Web/HTML', '/wiki/World_War_II', 'https://www.mozilla.org/', '//ex.com/abc',
  'parsing.html#parsing', '#parsing', '/static/a.119994ed445212c7.woff2', '/x/y.html#z', 'mailto:x@y.z',
  'javascript:void(0)', '/en-US/docs/Glossary/Accessibility', '/Accessibility', '/ab12', '/a.bc', '/abc.png'];
ATTRS.href.push(...MORE_URLS);
ATTRS.src.push(...MORE_URLS.slice(0, 8), '/frame2');
const ATTR_NAMES = Object.keys(ATTRS);
const WEIRD_IDS = ['a b', '1num', 'x:y', "q'x", 'é', '-', 'a.b', LONG.replace(/ /g, '-')];
const WEIRD_CLASSES = ['a:b', '1x', 'Upper', 'x.y', LONG.replace(/ /g, '_')];

function attrsFor(r, ids) {
  const out = [];
  if (r.chance(0.25)) {
    const kind = r.next();
    const id = kind < 0.45 ? `u${ids.n++}` : kind < 0.85 ? `dup${r.int(3)}` : r.pick(WEIRD_IDS);
    out.push(['id', id]);
  }
  if (r.chance(0.4)) {
    const n = 1 + r.int(3);
    const cls = new Set();
    for (let i = 0; i < n; i++) {
      cls.add(r.chance(0.7) ? r.pick(COMMON_CLASSES) : r.chance(0.9) ? `r${r.int(40)}` : r.pick(WEIRD_CLASSES));
    }
    out.push(['class', [...cls].join(' ')]);
  }
  const extra = r.chance(0.5) ? r.int(4) : 0;
  const seen = new Set(out.map(([k]) => k));
  for (let i = 0; i < extra; i++) {
    const name = r.pick(ATTR_NAMES);
    if (seen.has(name)) continue;
    seen.add(name);
    out.push([name, r.pick(ATTRS[name])]);
  }
  return out;
}

function node(r, depth, ids, opts) {
  const tag = r.pick(TAGS);
  const n = { tag, attrs: attrsFor(r, ids), children: [] };
  if (!LEAF.has(tag) && depth < opts.maxDepth) {
    const kids = r.int(depth === 0 ? opts.width : Math.max(1, opts.width - depth));
    for (let i = 0; i < kids; i++) {
      const child = node(r, depth + 1, ids, opts);
      const reps = r.chance(0.15) ? 2 + r.int(4) : 1;
      for (let k = 0; k < reps; k++) n.children.push(structuredClone(child));
    }
    if (opts.shadow && r.chance(0.08) && tag.includes('-')) {
      n.shadow = [];
      const sk = 1 + r.int(3);
      for (let i = 0; i < sk; i++) n.shadow.push(node(r, depth + 1, ids, opts));
      if (r.chance(0.6)) n.shadow.splice(r.int(n.shadow.length + 1), 0, slot(r, n.children));
    }
  }
  if (r.chance(0.04) && depth < opts.maxDepth) {
    const leaf = r.pick(['circle', 'clipPath', 'linearGradient', 'path']);
    n.children.push({ tag: 'svg', svg: true, attrs: [], children: [{ tag: leaf, svg: true, attrs: [['r', '2']], children: [] }] });
  }
  return n;
}

/** A slot in a shadow root; named slots take the light children that name them. */
function slot(r, light) {
  if (light.length === 0 || r.chance(0.5)) return { tag: 'slot', attrs: [], children: [] };
  const name = `s${r.int(2)}`;
  for (const c of light) if (r.chance(0.5)) c.attrs.push(['slot', name]);
  return { tag: 'slot', attrs: [['name', name]], children: [] };
}

/** Body children of one random page. */
export function page(seed, opts = { maxDepth: 5, width: 6, shadow: true }) {
  const r = rng(seed);
  const ids = { n: 0 };
  const top = 1 + r.int(8);
  const out = [];
  for (let i = 0; i < top; i++) {
    const n = node(r, 0, ids, opts);
    const reps = r.chance(0.2) ? 2 + r.int(3) : 1;
    for (let k = 0; k < reps; k++) out.push(structuredClone(n));
  }
  return out;
}

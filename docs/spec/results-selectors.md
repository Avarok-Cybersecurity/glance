# Results: `target`, `ancestry` and `xpath`

The backwards-compatibility doc counts generated selectors as public API: for an unchanged page,
patch and minor releases return the same selectors, and tools track issues across runs by rule id
plus selector. A replacement should reproduce them. The generator is a heuristic; this chapter
describes it from observation, with the fixtures we generated as the authority.

## Structure (all three)

An array with one entry per **frame level**: entry 0 locates the outermost frame element (or the
node itself when it is in the top document), the next entry is evaluated inside that frame, and so
on. Each entry is a string, or — when the element sits in shadow DOM — an array of strings: the
shadow host selector(s) followed by the selector inside the innermost shadow root, each evaluated
in the previous host's shadow root. `xpath` entries are always strings.

| Element | `target` |
|---|---|
| top-document element | `['#uniq']` |
| in open shadow root of `#host1` | `[['#host1', 'p']]` |
| two shadow levels | `[['#host1', 'inner-el', '#deep']]` |
| in iframe `#f1` | `['#f1', 'p:nth-child(1)']` |
| iframe in iframe | `['#f1', '#inner', 'b']` |

Elements in closed shadow roots are never reported (not visible to the engine).

## Default `target` selector (per level)

The heuristic, with evidence counts, is in `docs/design/10-selectors.md`. In short:

- Feature counts come from the whole flattened tree, shadow roots included. Uniqueness checks
  run against the element's own root.
- 1. **Unique id**: `#` plus the id, escaped as by `CSS.escape` (`a b` → `#a\ b`, `1num` →
  `#\31 num`, `x:y` → `#x\:y`, `q'x` → `#q\'x`). An id is used only when it is non-empty and
  no other element in the root has it.
- 2. **Step**: up to three of the element's rarest features, classes and then attributes. A
  feature is taken only if fewer elements have it than have the element's tag.
  - Adding stops after a feature found on only that one element.
  - The tag is written only when no class was chosen: `.x`, `.b.c.a`,
    `img[data-role="img"][aria-label="x"]`, `input[type="text"]`. A unique tag has no rarer
    feature, so it stands alone: `a`, `svg`.
  - `href` and `src` match by URL suffix when one is acceptable (`a[href$="one"]`,
    `a[href$="#parsing"]`, `a[href$="mozilla.org/"]`). Otherwise they match the full value
    (`img[src="/i/a.png"]`).
  - These attributes are never used: `id`, `class`, `style`, `tabindex`, `disabled`, `checked`,
    `selected`, `xmlns`, `aria-busy`, `aria-checked`, `aria-disabled`, `aria-expanded`,
    `aria-grabbed`, `aria-invalid`, `aria-pressed`, `aria-selected`, `aria-valuenow` and
    `aria-activedescendant`. Nor are namespaced names, or values over 30 characters.
- 3. **Position**: `:nth-child(n)` is added when a DOM sibling also matches the step
  (`button:nth-child(15)` beside a `button[disabled=""]`).
- 4. **Ancestors**: positioned ancestor steps are prefixed one at a time until the chain is
  unique (`body > img[alt=""]`, `section:nth-child(11) > span`). `:root` is used when even the
  chain from the top is not unique.

All attribute values are double-quoted; selectors use only the supported subset (type, class,
id, attribute `=`/`$=`, `:nth-child`, child combinator).

## `absolutePaths: true`

`target` becomes a full child-combinator path from the root's top element. Every step is the
element's step as above, positioned when a sibling matches it, or `:root` when that path is not
unique. The table was observed on pages where every ancestor is a bare tag or has a unique id
(**obs**):

| Default | Absolute |
|---|---|
| `#uniq` | `html > body > main > #uniq` |
| `li:nth-child(1)` | `html > body > main > ul > li:nth-child(1)` |
| `section:nth-child(11) > span` | `html > body > main > section:nth-child(11) > span` |
| `p:nth-child(1)` (in `div#wrap`) | `html > body > main > #wrap > p:nth-child(1)` |
| `td:nth-child(2)` | `html > body > main > table > tbody > tr > td:nth-child(2)` |
| `[['#host1','inner-el','#deep']]` | `[['html > body > main > #host1', 'div > inner-el', '#deep']]` |
| `['#f1','p:nth-child(1)']` | `['html > body > main > #f1', 'html > body > div > p:nth-child(1)']` |

## `ancestry`

Full path from the root's top element, every step `tag` or `tag:nth-child(n)`; ids and classes
never appear. `:nth-child(n)` is present unless the element is the only element child of its
parent; `html`, `head` and `body` are always written bare; tags are lower-case (`clippath`)
(**obs**):

`html > body > main > div:nth-child(1)`, `html > body > main > ul:nth-child(10) > li:nth-child(1)`,
`html > body > main > svg:nth-child(17) > circle`, shadow:
`['html > body > main > my-el:nth-child(18)', 'div:nth-child(2) > inner-el', 'span']`, frame:
`['html > body > main > iframe:nth-child(20)', 'html > body > div:nth-child(1) > p:nth-child(1)']`.
`frameSelector` in `getFrameContexts` uses this form.

## `xpath`

One string per frame level (shadow levels collapse into one string, relative to the innermost
shadow root):

- element whose id exactly one element **of the document** carries, whatever the element's own
  root (a shadow `ul#q` whose id the document lacks gives `/ul`): `//tag[@id='value']` (single quotes; a quote inside the id is not
  escaped: `//div[@id='q'x']`);
- otherwise a path of tag steps from the nearest ancestor with a unique id
  (`//div[@id='wrap']/p[2]`, `//div[@id='wrap']/section/span`) or from the root
  (`/html/body/main/p[3]`); each step is the tag name, followed by `[n]` (1-based index among
  siblings with the **same tag**) only when n > 1 (`/html/body/main/ul/li`, `…/li[2]`);
- inside shadow DOM the path is relative to the shadow root: `/p`, `/span`.
- tag names are lower-case (`svg`, `circle`, `p` for `<P>`).

## `html`

`axe.utils.getElementSource`: the element's outer HTML; when long, the opening tag only (and long
attribute lists cut), ending ` ...>` (`api-utils.md`). Attributes appear as serialised by the
browser (`data-t=""` for a value-less attribute).

## Fixture source

`tools/blackbox/tmp/targets.mjs`, `targets2.mjs`, `xp.mjs` (inputs listed in `SOURCES-A.md`). The
three tables above and the lists in `options-context.md` are their outputs.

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

Uniqueness is always tested against the element's own root (its document or shadow root).

1. **Unique id** — if the element's `id` is non-empty and no other element in the root has it:
   `#` + the id escaped as by `CSS.escape` (`a b` → `#a\ b`, `1num` → `#\31 num`, `x:y` →
   `#x\:y`, `q'x` → `#q\'x`). Duplicated ids are never used.
2. **Own features** — otherwise build a selector from the element's distinguishing features and
   use the first that is unique in the root:
   - its tag name alone when the tag is unique (`a`, `img`, `svg`, `circle`, `html`, `body`);
   - class names, rarest first, without the tag (`.other`, `.d`, `.cls-zzzzz`); several classes
     are combined when needed (`.b.c.a`, ordered by increasing frequency, ties in attribute order);
   - attributes combined with the tag: `type`, `name`, `role`, `for`, `title`, `alt`, `lang`,
     `aria-label`, `data-*` and others, as `tag[attr="value"]` (`input[type="text"]`,
     `input[name="first"]`, `label[for="zz"]`, `div[role="dialog"]`, `div[data-foo="1"]`,
     `img[alt="d"]`). An attribute shared by every candidate is not distinguishing and is skipped.
   - URL attributes (`href`, `src`): when the value ends in a plain path segment, a suffix match on
     that segment (`a[href$="one"]` for `/one`, `iframe[src$="frame2"]` for `/frame2`); otherwise
     the full value (`a[href="https://ex.com/p?q=1#h"]`, `img[src="/i/a.png"]`,
     `img[src="data:image/png;base64,AAAA"]`).
   - When features alone are not unique, `:nth-child(n)` (1-based position among all element
     siblings) is appended to the best feature selector: `div[role="tab"]:nth-child(1)`,
     `a[href$="two"]:nth-child(2)`, `.note:nth-child(7)`, `.b.c.a:nth-child(4)`, or to the tag:
     `li:nth-child(2)`, `div:nth-child(2)` (duplicate-id siblings), `a:nth-child(5)`.
3. **Ancestors** — if the result is still not unique in the root, prefix the parent's selector
   (computed the same way but kept as short as possible) with ` > `, repeating upward:
   `section:nth-child(11) > span`, `div:nth-child(1) > div > div > span`, `div > inner-el`
   (inside a shadow root).

All attribute values are double-quoted; selectors use only the supported subset (type, class,
id, attribute `=`/`$=`, `:nth-child`, child combinator).

## `absolutePaths: true`

`target` becomes a full child-combinator path from the root's top element, every ancestor step
written as `#id` (unique id), or the tag name, plus `:nth-child(n)` when a sibling shares its tag;
the final step is the element's default selector (**obs**):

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
parent; `html` and `body` are always written bare (**obs**):

`html > body > main > div:nth-child(1)`, `html > body > main > ul:nth-child(10) > li:nth-child(1)`,
`html > body > main > svg:nth-child(17) > circle`, shadow:
`['html > body > main > my-el:nth-child(18)', 'div:nth-child(2) > inner-el', 'span']`, frame:
`['html > body > main > iframe:nth-child(20)', 'html > body > div:nth-child(1) > p:nth-child(1)']`.
`frameSelector` in `getFrameContexts` uses this form.

## `xpath`

One string per frame level (shadow levels collapse into one string, relative to the innermost
shadow root):

- element with a unique id: `//tag[@id='value']` (single quotes; a quote inside the id is not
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

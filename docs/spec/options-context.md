# The context argument

The context says which parts of the page are tested. It resolves to an **include** list and an
**exclude** list of selectors or nodes. A node is in context when its nearest included-or-excluded
ancestor-or-self (in the flattened tree) comes from the include list. Content inside an included
node is included; content inside an excluded node is excluded; the closer selection wins.

## Forms

| Form | Meaning |
|---|---|
| omitted / `undefined` / `document` | include the whole document (page context) |
| `Element` | include that element (must be attached to the document) |
| `NodeList` or array of elements | include each |
| CSS selector string | include every match (`'nav, main'` works) |
| array of selectors / labelled selectors / frame-selector arrays | include each |
| `{ include?, exclude? }` | explicit lists; each side takes any of the forms above |
| `{ fromFrames: [...] }` | a labelled frame selector (include) |
| `{ fromShadowDom: [...] }` | a labelled shadow-DOM selector (include) |

When `include` is missing, empty (`[]`), or the context is an empty array, the include list is
the whole document (**obs**: `[]`, `{ include: [] }`, `{ exclude: [] }` all test everything and
keep page-level behaviour).

### Selector items

- **string**: a CSS selector evaluated with `querySelectorAll` in the current document; invalid
  selectors throw the browser's `DOMException`.
- **`{ fromShadowDom: [host₁, …, hostₙ, target] }`**: each string selects shadow hosts inside the
  previous host's open shadow root (the first inside the document); the last selects elements in
  the innermost shadow root. A length-one array is accepted and acts like a plain selector.
  Elements slotted into a shadow tree are addressed by their **light DOM** position (docs).
- **`{ fromFrames: [frame₁, …, frameₙ, target] }`**: each entry selects frame elements (a string
  or a `fromShadowDom` object, for frames inside shadow DOM); the last entry is the selector inside
  the innermost frame (string or `fromShadowDom`). A `fromShadowDom` that itself contains a
  `fromFrames` throws (`api-run.md`).
- **legacy arrays** (what `target` looks like): an array whose elements are per-frame selectors,
  each a string or an array of strings for shadow DOM. Because `target` is itself an array, a
  context built from targets must wrap them in an outer array: `[['#fr', '#fi'], ['#m1']]`.
- A plain object that is not one of the above, placed inside an array (`[{ foo: 1 }]`), was
  silently treated as "no restriction": the whole document was tested (**obs**). Treat as
  undefined behaviour.

### Validation (obs, messages in `api-run.md`)

- Include entries that resolve to no element at all → `No elements found for include in page
  Context` (a selector list mixing a match and a non-match is fine: `['#nothing', '#m1']` tests
  `#m1`).
- Excludes that match nothing are fine.
- A `fromFrames` include whose last selector matches nothing inside the frame makes the frame
  raise `No elements found for include in frame Context`, which rejects the run.

## Observed include/exclude results

Page (all `img` lack `alt`): `header > img#h1`, `main > img#m1`, `main > div.ad > img#m2`,
`main > div.ad > div.keep > img#m3`, `footer > img#f1`, `my-host#host` with shadow
`img#s1` and `div.ad > img#s2`, and `iframe#fr` whose document holds `form > img#fi` and
`img.ad`. `image-alt` violation targets:

| Context | Targets |
|---|---|
| `document` | `#h1 #m1 #m2 #m3 #f1 [#host,#s1] [#host,#s2] [#fr,#fi] [#fr,.ad]` |
| `'main'` | `#m1 #m2 #m3` |
| `'main, footer'` | `#m1 #m2 #m3 #f1` |
| `['header','footer']`, NodeList or array of those elements | `#h1 #f1` |
| `{ exclude: '.ad' }` | `#h1 #m1 #f1 [#host,#s1] [#host,#s2] [#fr,#fi] [#fr,.ad]` |
| `{ include: 'main', exclude: '.ad' }` | `#m1` |
| `{ include: ['main', '.keep'], exclude: '.ad' }` | `#m1 #m3` (the nearer include wins) |
| `{ include: '.ad', exclude: 'main' }` | `#m2 #m3` |
| `{ fromFrames: ['#fr', 'form'] }` | `[#fr,#fi]` |
| `{ exclude: [{ fromFrames: ['iframe', '.ad'] }] }` | everything except `[#fr,.ad]` |
| `{ fromShadowDom: ['#host', '.ad'] }` | `[#host,#s2]` |
| `{ exclude: { fromShadowDom: ['#host', '.ad'] } }` | everything except `[#host,#s2]` |
| `[['#fr', 'form']]` (legacy) | `[#fr,#fi]` |
| `[[['#host', '#s1']]]` (legacy shadow) | `[#host,#s1]` |
| `[['#fr', '#fi'], ['#m1']]` (prior targets) | `#m1 [#fr,#fi]` |
| `'#host'` (shadow host) | `[#host,#s1] [#host,#s2]` (shadow content of an included host is included) |
| `'#fr'` (an iframe element) | `[#fr,#fi] [#fr,.ad]` (the whole frame document is in context) |

Results are always ordered by document position, not by the order of include entries.

## Context and frames

- When an `iframe`/`frame` element is in context, its document is tested; the frame receives the
  part of the context that applies inside it (see `getFrameContexts`, `api-frames.md`). A frame
  whose element is included as a whole is tested as a full page (`page: true`), so rules like
  `region` run inside it as for a page (**obs** `'#fr'` context: `region` passes in the frame).
- Frame results are prefixed with the frame element's selector in `target`.

## Context and page-level rules

The context counts as the whole page when the include list is the document. Excludes do not
change that. Page-level rules (`bypass`) only run then; otherwise they are absent from results
(`api-run.md`). The `document-title` rule (selector `html`) is `inapplicable` when `html` is not
in context.

## Context for `runPartial`

Same forms; it only affects the current window. Use `axe.utils.getFrameContexts(context)` to get
each frame's derived context and pass that to the frame's `runPartial`.

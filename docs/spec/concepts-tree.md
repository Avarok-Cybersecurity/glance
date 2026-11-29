# Concepts: the flattened tree, shadow DOM, iframes

## Flattened tree

Basis: DOM Standard (shadow trees, slots, "flat tree" as used by CSS Scoping). The engine works on
a tree equivalent to the browser's flat tree (**obs**, probes `utils.mjs`, `targets*.mjs`,
`names.mjs`):

- A shadow host's children in the tree are its **open** shadow root's children, not its light
  children.
- A `<slot>` is replaced by the nodes assigned to it; when nothing is assigned, by the slot's own
  fallback children.
- Light children of a host that no slot receives are not in the tree (rules never see them).
- **Closed** shadow roots are opaque: the host is in the tree, its shadow content is not
  (nothing inside is ever reported, and its text does not contribute to names).
- `<template>` content (a separate document fragment) is not in the tree.
- Text nodes are part of the tree (the `raw` reporter's `nodeIndexes` count them,
  `api-reporters.md`); comments are not reported.

Document order of the flattened tree defines node order in results (`results-semantics.md`).

### Public surface

- `axe.utils.getFlattenedTree(node?)` — builds the tree from `node` (default
  `document.documentElement`) and returns an array holding the root virtual node. **Side
  effect** (**obs**): it replaces the tree the engine caches for `commons` calls made between
  `setup` and `teardown`.
- Virtual node fields documented for rule authors (developer guide): `actualNode` (the DOM node),
  `children`, `parent`, `shadowId` (identifier of the shadow tree the node lives in; `undefined`
  in the light tree), and attribute/property accessors (`attr(name)`, `hasAttr(name)`,
  `props.nodeName`, `props.nodeType`, …).
- `axe.utils.getNodeFromTree(node)` maps a DOM node to its virtual node;
  `axe.utils.querySelectorAll(vNode, selector)` matches CSS selectors over the flattened tree,
  crossing open shadow boundaries; `axe.utils.contains(vA, vB)` tests flattened ancestry
  (`api-utils.md`).

### Selectors and contexts across shadow boundaries

- Context items address shadow content with arrays (`{ fromShadowDom: ['#host', 'p'] }` or the
  nested-array form), `options-context.md`.
- Result targets for shadow content are arrays (`results-selectors.md`).
- `aria-labelledby`, `for` and other idrefs resolve only in the referring element's own root
  (`concepts-accessible-name.md`); a reference out of a shadow root does not resolve.
- CSS inheritance and visibility follow the flattened tree, so a slotted light node inside a
  `display:none` shadow wrapper is hidden.

## Iframes

Basis: HTML (nested browsing contexts, `postMessage`), the reference package's public frame
documentation (`api-frames.md`).

- With `iframes: true` (default), each `iframe`/`frame` element inside the context is a frame to
  test. The engine must already be loaded in the frame (it is not injected by the engine itself;
  tools inject it into every frame, `api-reporters.md` § source).
- A frame inside an open shadow root is addressed with a shadow-array `frameSelector`
  (`api-frames.md` § getFrameContexts).
- Each frame is tested with the part of the context that addresses it (`options-context.md`
  § frames); results are merged into the parent's results with the frame's selector prepended
  to every `target`, `ancestry` and `xpath`, and nodes placed at the frame element's position.
- Untestable frames (no engine, no answer to the ping within `pingWaitTime`, or a cross-origin
  frame whose origin is not in `allowedOrigins`) yield an `incomplete` `frame-tested` node
  (`results-shape.md`). With the ping disabled, a frame that never answers rejects the whole run
  after `frameWaitTime` (`api-frames.md`).
- Frame-level rule state is not shared: page-level rules (`pageLevel: true`, such as `bypass`)
  run only in the top-level context, and rules with `after` steps receive the combined results of
  all frames before reduction (e.g. `frame-title-unique` compares titles across the page).
- `runPartial`/`finishRun` replace messaging: the caller runs `runPartial` in each frame
  (`utils.getFrameContexts` lists them with their `frameSelector` in `ancestry` form) and passes
  the results to `finishRun` in the top window (ordering and `null` entries: `api-frames.md`).

## Document scope

- `context` defaults to the whole `document`; selectors are evaluated against the top document,
  frame entries against each frame's document.
- `html` and `head` are in the tree: rules on `<title>`, `<meta>` and `<html lang>` see them even
  though `head` is not rendered; such rules therefore cannot use the hidden-element filter
  (`document-title`, `meta-viewport`, `meta-refresh` report `head` content).

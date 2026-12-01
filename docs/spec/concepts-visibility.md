# Concept: hidden and visible

Rules rely on three distinct notions. Standards basis: HTML (rendering, `hidden`, `inert`,
`details`, `dialog`), CSS Display/Box/Visibility/Contain (`display`, `visibility`,
`content-visibility`, `opacity`, `clip`, `clip-path`, `overflow`), WAI-ARIA 1.2 §7.1 "Excluding
elements from the accessibility tree" (`aria-hidden`), HTML-AAM.

## 1. Hidden for everyone

The element is not rendered at all, so no user perceives it. True when any of:

- computed `display: none` on the element or an ancestor in the flattened tree (this covers the
  `hidden` attribute and `<head>` content by the UA style sheet). Light-DOM children of a shadow
  host that no slot renders are not in the flattened tree at all (`concepts-tree.md`);
- computed `visibility: hidden` or `visibility: collapse` on the element (inherited, so a child
  that sets `visibility: visible` inside a hidden parent is **not** hidden);
- the element is in a closed `<details>` and is not its first `<summary>`;
- an ancestor has `content-visibility: hidden` (its content is skipped);
- the element is inside a `<dialog>` that is not open.

`hidden="until-found"` content is **not** treated as hidden (**obs**), nor are `opacity: 0`,
clipping, off-screen positioning, `font-size: 0`, `transform: scale(0)`, `text-indent` tricks or
`color: transparent`.

This is the notion behind a rule's `excludeHidden` flag (default `true`): candidate elements that
are hidden for everyone are dropped before matching, so such rules report them neither as passes
nor as violations.

## 2. Visible to assistive technology (in the accessibility tree)

Not hidden for everyone **and** not excluded from the accessibility tree:

- no `aria-hidden="true"` on the element or any flattened-tree ancestor (`aria-hidden="false"`
  has no effect, and an `aria-hidden="false"` child cannot undo a hidden ancestor);
- not inside an `inert` subtree.

Visually hidden "screen-reader only" text (1px clip, `clip-path: inset(50%)`, off-screen
positioning, `opacity: 0`) **is** visible to assistive technology and contributes to accessible
names (`concepts-accessible-name.md`).

## 3. Visible on screen

Not hidden for everyone **and** actually painted somewhere a sighted user could see by scrolling:

- `opacity: 0` on the element or an ancestor → not on screen;
- clipped to nothing: `clip: rect(0 0 0 0)`/`rect(1px …)` style visually-hidden patterns,
  `clip-path` that leaves no area (for example `inset(50%)`);
- positioned off the page towards the left or top where it cannot be scrolled to (`left:-9999px`,
  `top:-9999px`) → off screen; content further **down** or right (below the fold) is on screen;
- fully cut off by an ancestor (or the element itself) with `overflow: hidden` — including one
  hidden on **both** axes and under 2px wide or high, which shows nothing (**obs**,
  blink/x-clip-tiny: 1.9px hides, 2px does not; a 1.75×3.5px box of padding alone hides;
  hidden on one axis only, or `hidden clip`, does **not** hide a 1px box:
  color-contrast/x-clip-tiny-*, label-content-name-mismatch/37-43), an element whose own box has no area (zero width or height) inside any
  `overflow: hidden` ancestor (**obs**, blink/x-zero-area-in-hidden), or content beyond the
  visible height of a fixed-height `overflow: hidden` box. `overflow: clip` does **not** cut
  off here (**obs**, blink/x-overflow-clip). Content beyond the edge of a **scrollable** (`overflow: auto/scroll`)
  container counts as on screen. A zero-sized ancestor with visible overflow does not hide.
- an element with `display: contents` has no box of its own (0x0 at the origin), so it is not
  placed off the page by its own position; its own `opacity: 0` still hides it (**obs**,
  blink/x-display-contents). The same holds for elements with no computed style (below);
- `aria-hidden` and `inert` do not affect on-screen visibility.

## Elements with no computed style

Chrome computes no style for the descendants of `<video>` and `<audio>` (their fallback
content, `<source>` and `<track>`): every computed property reads `""` and the border box is
0x0 at the origin (**obs**). The reference treats such an element as present (**obs**,
color-contrast/x-media-fallback-rules, blink/x-media-fallback):

- it is **not** hidden for everyone: an empty `visibility` is not `hidden`, an empty `display`
  is not `none`, so rules apply to it (image-alt, button-name, link-name, list, valid-lang, …);
  `visibility: hidden` on the media element does not reach it;
- on screen, it has no box of its own to place off the page, so only its ancestors decide:
  `opacity: 0` on one, or any `overflow: hidden` one (its box has no area), puts it off screen;
  an ancestor moved off the page (`left:-9999px`) or the media element's own `overflow: clip`
  does not;
- color-contrast never tests it (its text has no box).

glance receives such a row as all-empty values and parses it as the explicit "uncomputed" row
(`StyleRow::uncomputed`: keywords `Uncomputed`, numbers NaN, strings empty). A row with only
some values empty is still a host error. Unslotted light-DOM children of a shadow host also
read `""`, but they are not in the snapshot (`concepts-tree.md`).

## Observed matrix

Each row: one `span` (or the noted element) placed as shown; columns: hidden for everyone (H),
visible to AT (AT), visible on screen (S). Probe `visible.mjs` (**obs**).

| Technique | H | AT | S |
|---|---|---|---|
| plain text | – | ✓ | ✓ |
| `display:none` on self / on parent | ✓ | – | – |
| `visibility:hidden` | ✓ | – | – |
| `visibility:hidden` parent, `visibility:visible` child | – | ✓ | ✓ |
| `visibility:collapse` | ✓ | – | – |
| `opacity:0` self / parent | – | ✓ | – |
| `hidden` attribute | ✓ | – | – |
| `hidden="until-found"` | – | ✓ | ✓ |
| `aria-hidden="true"` self / parent | – | – | ✓ |
| `aria-hidden="false"` | – | ✓ | ✓ |
| inside `inert` | – | – | ✓ |
| 1px clip "sr-only" pattern | – | ✓ | – |
| `clip-path: inset(50%)` | – | ✓ | – |
| `left:-9999px` / `top:-9999px` | – | ✓ | – |
| `top:5000px` (below the fold) | – | ✓ | ✓ |
| inside 0×0 `overflow:hidden` box | – | ✓ | – |
| inside 0×0 box, overflow visible | – | ✓ | ✓ |
| `font-size:0`; `transform:scale(0)`; `text-indent:-9999px`; `color:transparent` | – | ✓ | ✓ |
| inside closed `<details>` (not summary) / open `<details>` | ✓ / – | – / ✓ | – / ✓ |
| inside `content-visibility:hidden` | ✓ | – | – |
| inside closed `<dialog>` / open `<dialog open>` | ✓ / – | – / ✓ | – / ✓ |
| below the visible part of a 10px-high `overflow:hidden` box | – | ✓ | – |
| below the visible part of a 20px-high `overflow:auto` box | – | ✓ | ✓ |
| inside a 1.9px-wide / 2px-wide `overflow:hidden` box | – | ✓ | – / ✓ |
| inside a 1px-wide `overflow:clip` box; `overflow-x:hidden` only | – | ✓ | ✓ |
| `<area>` of a displayed image map; `<option>` of a closed `<select>` | – | ✓ | ✓ |

`<template>` content is not part of the tree at all; `<noscript>` content (scripting on) contains
no elements.

## Legacy `commons.dom.isVisible(el, screenReader?)`

Documented in the developer guide. It is an older approximation and differs from the notions above
(**obs**): with `screenReader` false it returns `false` for `opacity:0`, clipping and off-screen,
but `true` for `visibility:collapse`, closed `<details>` content and `content-visibility:hidden`
content; with `screenReader` true it ignores opacity, clipping and off-screen positioning and
`inert`, but returns `false` for `aria-hidden` content. New rule code should use the three notions
above; the legacy function is kept only for API compatibility.

## Hidden content and the engine's own scope

The engine never inspects closed shadow roots, cross-origin frames without messaging permission,
or frames without the engine loaded; those are reported by `frame-tested` (frames) or simply not
seen (closed shadow roots).

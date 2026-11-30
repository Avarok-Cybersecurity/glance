# color-contrast (1 of 4): metadata, applicability, data, colour model

Notation: rules-visual-00-conventions.md. Case numbers (`#NN`) refer to the tables in
rules-visual-color-contrast-3.md.

## Metadata

| Field | Value |
|---|---|
| id | `color-contrast` |
| impact | `serious` (violations and incompletes both report `serious`) |
| tags | `cat.color, wcag2aa, wcag143, TTv5, TT13.c, EN-301-549, EN-9.1.4.3, ACT, RGAAv4, RGAA-3.2.1` |
| enabled by default | yes |
| WCAG | 1.4.3 Contrast (Minimum), level AA |
| ACT rules | afw4f7 (text has minimum contrast), 09o5cg (text has enhanced contrast; shared with the AAA sibling) |
| checks | `any: [color-contrast]` (one check, same id as the rule) |

The sibling `color-contrast-enhanced` (tags `cat.color, wcag2aaa, wcag146, ACT`, impact
`serious`, off by default) uses one check `color-contrast-enhanced` with identical behaviour and
data except the default expected ratios are 7 (normal) and 4.5 (large); case #86 shows
`expectedContrastRatio:"7:1"` and a pass at exactly 7.00.

## Applicability (observed)

A node is tested when **all** of the following hold:

1. It is an element that directly owns at least one text node with non-whitespace characters
   (#49: the `<p>`, its `<span>` child and its `<a>` child are three separate nodes; #a1 in file 3:
   a wrapper `<div>` whose text is all inside a child `<p>` is not itself tested), or it is a text
   form control showing a value: `input` (text-like and button-like types), `textarea`,
   `select`, `button` (#38, #39, #89, #a7). An empty `input` with only a placeholder is still
   tested with its own `color` (#40), not the placeholder colour.
2. The text is visible: not `display:none`, `visibility:hidden`, zero opacity on itself or an
   ancestor (#a3, #o-op-0), clipped to nothing (#22), inside a zero-height overflow-hidden
   box (#a4), moved fully off-screen horizontally (#37, #a2 `text-indent:-9999px`), `font-size:0`
   (#87), inside (or being) a box under 2px wide or high with `overflow:hidden` on both axes
   (x-clip-tiny; `overflow:clip`, `hidden clip` or hidden on one axis still test the text:
   x-clip-tiny-clip, -overflow-x-only; the visibility fact of concepts-visibility.md section 3).
   An element with no box of its own (`display:contents`, or no computed style) is not tested
   for its own text, though that text is laid out and its child elements are tested
   (x-display-contents-text, -in-p, -with-child; label/37).
   Text below the fold of the page **is** tested (#36). `aria-hidden="true"` does **not**
   exclude (#50); `inert` does (#90).
3. It is not disabled: a native disabled control, anything inside a disabled `fieldset`, a
   `<label>` associated with or wrapping a disabled control, an element with
   `aria-disabled="true"` or inside an `aria-disabled="true"` group, and a disabled `select`
   (#18-#20, #o-label, #o-fieldset, #o-select, #o-roles).
4. The text is not made only of punctuation or only of emoji (both `NA`), while text made only of
   other symbol characters (arrows, stars, math operators, private-use code points) yields an
   `incomplete` with `messageKey:"nonBmp"` under the default `ignoreUnicode:true` (#26-#28,
   #u-star, #u-math, #u-punct). Mixed text containing letters or digits is tested
   normally (#u-mixed).
5. Shadow DOM content is tested; its target is a shadow-piercing array `[["#h","p"]]` (#a5).
   SVG `<text>` is applicable and comes back `incomplete` / `imgNode` (#48).

## The check result

The check returns pass, fail or incomplete for each node:

- **fail** when foreground and background are both determined and the ratio is below the
  expected ratio for the text size, unless a threshold option excludes it (file 2).
- **pass** when the ratio is at or above expected, or when a min/max threshold option excludes
  the node (the pass then carries only `{contrastRatio: <unrounded>}`, #59, #60 in file 2).
- **incomplete** when a colour cannot be determined or the result is not trustworthy; the reason
  is the `messageKey` (table in file 2).

### `data` shape and key order

Observed objects (JSON key order as emitted):

| Situation | Keys, in order |
|---|---|
| fail | `fgColor, bgColor, contrastRatio, fontSize, fontWeight, messageKey (null), expectedContrastRatio` |
| fail involving a text shadow | as fail, then `shadowColor`; `messageKey` may be `"fgOnShadowColor"` or `"shadowOnBgColor"` |
| pass | `fgColor, bgColor, contrastRatio, fontSize, fontWeight, expectedContrastRatio` (no `messageKey` key at all), plus `shadowColor` when a shadow was used |
| pass excluded by a threshold option | `contrastRatio` only, unrounded (for example `1.6059285649300714`) |
| incomplete, colours known (`equalRatio`, `shortTextContent`) | same keys as fail, `messageKey` set |
| incomplete, background unknown (`bgImage`, `bgGradient`, `bgOverlap`, `imgNode`, `elmPartiallyObscured`) | `contrastRatio (0), fontSize, fontWeight, messageKey, expectedContrastRatio` |
| incomplete `pseudoContent` | `fontSize, fontWeight, messageKey, expectedContrastRatio` (no contrastRatio) |
| incomplete `nonBmp`, `complexTextShadows` | `messageKey` only |

Field formats:

- `fgColor`, `bgColor`, `shadowColor`: lowercase `#rrggbb` of the **flattened opaque** colour
  (alpha already composited), e.g. `#808080` for `opacity:.5` black on white (#09).
- `contrastRatio`: a number **truncated** (floored) to two decimals, trailing zeros dropped:
  WCAG ratio 4.4776 → `4.47`, 2.849 → `2.84`, 4.4995 → `4.49`, 4.50006 → `4.5`, 21 → `21`
  (#01, #08, #51, #52). The pass/fail decision uses the unrounded value (#51 fails at 4.4995).
- `fontSize`: `"<pt>pt (<px>)"` where pt = computed px × 0.75 printed with one decimal and px is
  the computed value as CSS serialises it: `"12.0pt (16px)"`, `"10.0pt (13.3333px)"`,
  `"14.0pt (18.6px)"`, `"17.9pt (23.9px)"`.
- `fontWeight`: `"bold"` when the computed weight is ≥ `boldValue` (default 700), else
  `"normal"` (#07 weight 600 → normal; #54 700, 800 and `<b>` → bold).
- `expectedContrastRatio`: `"<n>:1"`, `"4.5:1"`, `"3:1"`, `"7:1"`.

`relatedNodes` (fail and some incompletes): the elements whose painted backgrounds formed the
resolved background, nearest first, e.g. `[div, body]` for a translucent `div` over the body
(#12), only the opaque inner `div` for nested opaque boxes (#43), `[html]` when only the root is
painted (#85), the control itself for form controls (#38, #a7), the background-image owner for
`bgImage`/`bgGradient` (#13, #14, #a10), the image for `imgNode` (#17), the element itself for
`pseudoContent` (#32). `bgOverlap` has none (#15). When the text sits where nothing paints a
background (e.g. an absolutely positioned child outside its parent's box) bgColor resolves to
white and `relatedNodes` is empty (#o-child-out, #45, #104).

## Large text

Large = computed size ≥ `largeTextPt` (18pt = 24px), or bold and size ≥ `boldTextPt` (14pt ≈
18.67px). Comparison uses unrounded pt: 24px → 3:1 (#03), 23.9px → 4.5:1 (#04), bold 18.67px →
3:1 (#05), bold 18.6px (13.95pt, displayed `14.0pt`) → 4.5:1 (#06). Em units resolve first (#102).

## Foreground colour

1. Start from computed `color`; if `-webkit-text-stroke-width` ≥ `textStrokeEmMin` × font-size
   (default 0.03em, inclusive: 0.72px at 24px qualifies, 0.70px does not), use the stroke colour
   instead (#41, #98, #99). The stroke colour's alpha is composited over the background (#100).
2. Multiply alpha by the element's and every ancestor's `opacity` (#09, #11, #o-op-.05).
3. Composite the translucent result over the resolved background (#10: `rgba(0,0,0,.4)` on white
   → `#999999`; #o-fg-alpha: `rgba(255,255,255,.5)` over `#808080` → `#c0c0c0`).
4. `color:transparent` behaves as fully transparent: fg equals bg → `equalRatio` (#24), unless a
   zero-blur, zero-offset text shadow paints the glyphs (#92 passes with fg `#000000`).
5. CSS colour functions are resolved by the browser to sRGB before use (`oklch`, `color()`,
   `color-mix`, `hsl`, named colours: #46, #70-#72).

## Background colour (observed model)

Walk the elements painted under the text, top to bottom, compositing each `background-color`
until an opaque layer is reached; if none, the canvas is white:

- Translucent backgrounds composite (#12: `rgba(0,0,255,.5)` on white → `#8080ff`).
- The root's background counts when the body is transparent (#85).
- A `z-index:-1` positioned sibling that paints fully behind the text box counts as background
  (#84 → black). A positioned, later-in-paint-order box that covers part or all of the text box,
  even a fully transparent one, gives `incomplete` / `bgOverlap` (#15, #16, #o-abs-under).
- A partially covering box that does not intersect the element's own box is ignored (#44, #101
  narrow black boxes over the text line: plain fail with white bg). Exact geometry of what counts
  as "overlap" is ambiguous; see file 2.
- `background-image` (url or gradient) on any layer reached before an opaque colour gives
  `bgImage` or `bgGradient` (#13, #14, #78, #a10); an `<img>`, `<svg>` or other replaced
  element under the text gives `imgNode` (#17, #48).
- Text in a scroll container scrolled out of view gives `elmPartiallyObscured` (#73).
- Not modelled: `filter` (#34 `invert(1)` ignored), `mix-blend-mode` (#35 ignored), and a fixed
  full-page overlay drawn above the text (#82 translucent and #83 opaque overlays are both ignored
  and the text is judged against the body).

## Page facts needed

DOM (own text nodes, shadow roots, labels/disabled state), Styles (color, opacity, background-*,
font-size, font-weight, text-shadow, -webkit-text-stroke-*, ::before/::after box and background,
display, visibility, clip, overflow, z-index, position), Boxes, Text boxes, Paint order at the
text's position, Scroll (to decide `elmPartiallyObscured`), Visibility.

# color-contrast (4 of 4): edges, coverage and scrolling

Notation as in rules-visual-color-contrast-3.md. These rules were recovered black-box (reference
run through conformance/ only) from the layout-rule fixtures the r-visual merge brought in
(css-orientation-lock, scrollable-region-focusable, avoid-inline-spacing, target-size), then
pinned with the `x-*` cases named below. `B` is the body wrapper with `background:none`.
`I/key` is incomplete with that `messageKey`; one-character text shows any incomplete as
`shortTextContent` (rule 7).

## 1. Where the text must lie to apply

The text is tested when the last text node's box **overlaps the element's own border box**.
Text wholly outside its own box is not tested, even on screen; text inside it is tested even
above or left of the page origin, as long as the box itself reaches the screen.

| case | body | out |
|---|---|---|
| x-text-outside-own-box | `text-indent:-200px` out of a 50px box; `text-indent:3000px` | NA |
| x-text-before-origin-in-box | 400px-high box at `top:-300px`, text at its top | P |
| x-rotated-text-before-origin | `transform:rotate(92deg)` on a wide wrapper | P |
| (probe) | box and text both above the origin (`margin-top:-200px`) | NA |

A scroll container's own box stretches over its scroll area, and its own text is judged as if
scrolled into view: only the part its box shows takes part in coverage and spread
(x-own-scroll-area: lines below a 50px `overflow:auto` box P, the same with `hidden` or
`visible` NA; `text-indent:3000px` in an `auto` box P; `text-indent:-200px` NA).

## 2. `overflow: clip` hides nothing

Only `overflow: hidden` clips, for applicability and for every rule using on-screen
visibility (blink and avoid-inline-spacing agree): text below a 50px `overflow:clip` box, to
its right, or in a zero-high `overflow:clip` box is tested (x-overflow-clip-not-hiding).

## 3. The pixel past the middle (`bgOverlap`)

With `(x, y)` the middle of the sampled text box: when the element's own border box holds
`(x, y)` (edges included), it must also hold `(floor(x) + 1, floor(y) + 1)`, or the result is
`I/bgOverlap`. Only the right and bottom edges can fail.

| case | box | text | out |
|---|---|---|---|
| x-own-box-column | width 3.95 (right 11.94) | `x` (middle 12) | P: middle outside |
| | width 4, 4.5, 4.99 | `x` | I |
| | width 5 | `x` | P |
| | width 4.45 / 4.9 / 5.4 | `b` (middle 12.45) | P / I / P |
| | width 5.9 / 6.2 | `C` (middle 13.78) | I / P (floor, not round) |
| | width 8.5 / 9 | `bc` | I/bgOverlap / P |
| x-own-box-row | height 10 / 10.6 / 10.9 / 11 | `bc` (middle y 18.5) | P / I/bgOverlap / I / P |

### Where the stack is read

What lies above or below the text is read at that same pixel, `P = (floor(x) + 1,
floor(y) + 1)`, a box taking part when `left < P <= right` and `top < P <= bottom`. When the
element's own box does not hold the text's middle, `(x, y)` is the own box's middle instead.
x-hit-point, `b` in a 10px-wide `button` at (10, 10), middle (14.45, 24.3) at height 30:

| own height | cover | out |
|---|---|---|
| 30 | left 14.99 / 15 | I / P |
| 30 | right 14.6 / 15 | P / I |
| 30 | top 24.5 / 25; bottom 24.6 | I / P; P |
| 10 (middle (15, 15)) | left 15.5 / 16; right 15.9 / 16 | I / P; P / I |
| 10 | bottom 15.5 / 16; top 16 | P / I; P |

The page's own `elementsFromPoint` answers for `[x, x + 1) x [y, y + 1)`, so it lists every
box that holds `P`; target-size/50-small-under-big is the 10px row.

## 4. Coverage (`elmPartiallyObscured`)

Every layer that paints a background colour must cover the text that shows (each text box
less what `overflow: hidden` boxes, the element's own included, cut away):

- an ancestor in the stack: every text box (wrapped lines included);
- the element's own box: only when all the text is on one line, and only the boxes whose
  middle it holds;
- not a scroll container (it is judged as if scrolled to the text), nor the root element.

| case | body | out |
|---|---|---|
| x-cover-own | 16px-high grey box, one line | I/elmPartiallyObscured |
| | 10px-high grey box (middle below it) | P, bg grey |
| | no background; own `overflow:hidden` | P |
| x-cover-wrapped | grey box, text wrapping or split by `<br>` | P |
| | grey box, two text nodes on one line | I |
| x-cover-parent | 16px grey parent / bare parent / positioned parent | I / P / P |
| x-cover-body | 16px box alone in a white body (body is as short as the box) | I |
| x-cover-body-none | same, `B` | P |
| x-cover-wrapped-body | wrapping `line-height:1` text in a white body | I |
| x-cover-scrolled | text below a bare scroller, inside a tall grey box | P, bg grey |
| x-scroll-edge-bottom | text 1px past a bare scroller, tall body | P |
| | same over a grey scroller | P, bg grey |
| | second line below a bare scroller ending the body | I |

The x-scroll-1..7 and 73 results follow from this rule: the layers under a scrolled-away
text must cover where it actually is.

## 5. Text beside a scroller

Text out to either side of a scroll container counts as scrolled past it: only the ancestors
count, and a layer whose box misses the text box obscures (x-scroll-side: bare scroller
passes on the body, a grey scroller gives I, a dark box around a bare scroller gives the dark
colour; text straddling the right edge is judged in place).

## 6. Text spread over several boxes

`elmPartiallyObscuring` when the boxes under one text box differ from those under the first,
ancestors included: wrapped lines inside and outside a short parent differ, whatever the
parent paints (x-spread-parent). Each box is sampled at the middle of the part that shows,
cut by the element's own `overflow: hidden` or `clip` too (painting is cut by `clip`, though
§ 2 keeps such text applicable), and a box cut away wholly is left out: words wrapping out of
a 2px-wide `overflow:hidden` span past the body's end still pass (x-clip-tiny-3), and so do
those of a 1px `overflow:clip` or `hidden clip` span and of a 2px `hidden` one
(x-clip-tiny-clip, -hidden-clip, -hidden-2).

## 7. Boxes painted as nothing; one-character text

A non-inline box with a positive `width` and `height` whose border box comes out under 1px
on either axis is incomplete with no key, whether a transform or its own size shrank it
(x-collapsed-subpixel: `scale(0.044)` I, `scale(0.045)` judged as usual, which gives P or,
by the next-pixel rule, `bgOverlap` depending on where it lands; `scaleX(0.0005)` I,
`scaleX(0.001)` P; `width:0.5px` I). A box with no
height leaves its text unsized and is judged as usual.

`shortTextContent` replaces any incomplete result of one-character text, including the
collapsed case (x-collapsed-short: `rotateX(90deg)` and `scale(0)` on `x`).

## 8. What is not part of the stack

- Content the element itself scrolls: when the element is a scroll container whose content
  overflows it, its descendants do not count over its text; a listbox `select` with more
  options than fit passes, one whose options fit gives I/bgOverlap (x-scroll-own-content).
- `pointer-events: none` boxes are not skipped, though the page's hit test skips them: a clear
  or white cover gives I/bgOverlap (x-pe-none-cover). Inside the element they do not count.

## Not reproduced

A later in-flow sibling block under text that overflows its element's box is ignored by the
reference, even when it holds the sample point. glance counts it over the text (`bgOverlap`).
No fixture page needs it; the cases above keep their boxes apart.

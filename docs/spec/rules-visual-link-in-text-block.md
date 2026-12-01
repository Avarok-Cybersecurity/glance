# link-in-text-block

Notation: rules-visual-00-conventions.md. Default body wrapper. `P(x)` below stands for
`<p>This is a paragraph of text with x inside it and more words after it.</p>`, and `L(c)` for
`<a href="#" style="text-decoration:none;color:c">a link</a>`.

## Metadata

| Field | Value |
|---|---|
| id | `link-in-text-block` |
| impact | `serious` |
| tags | `cat.color, wcag2a, wcag141, TTv5, TT13.a, EN-301-549, EN-9.1.4.1, RGAAv4, RGAA-10.6.1` |
| enabled by default | yes |
| WCAG | 1.4.1 Use of Color (level A); technique G183 (3:1 link-to-text contrast plus a non-colour cue on focus/hover) and failure F73 |
| ACT | none listed |
| checks | `any: [link-in-text-block-style, link-in-text-block]` |

## Applicability (observed)

A node is tested when all hold:

1. It is a link: `<a href>` (an `<a>` without `href` is NA) or any element with `role="link"`
   (a `<span role="link" tabindex="0">` is tested, #20).
2. It is visible (display:none NA, #22) and is laid out inline: `display:inline-block` or
   `display:block` links are NA (#34, #lt-block).
3. It has text: an image-only link is NA (#33).
4. Its nearest block-level ancestor is a normal block container (a `p`, `div`, `li`, `td`,
   heading, `span`-wrapped link inside a `p` all count, #13, #30, #31, #lt-span, #lt-li); a
   `display:flex` parent does not (NA, #lt-flex). A link inside a list item that holds only the
   link is NA (#12, #11).
5. That block contains more non-link text than link text. Observed with link text `link`
   (4 characters) and surrounding text of length n before it: n = 3 or 4 → NA, n = 5, 8, 19, 30
   → tested (#lt-len). With surrounding `ab` and a 26-character link → NA. Two links and a
   space only → NA. Whitespace appears to be trimmed/collapsed before counting.
   Implemented rule (cases a0-c2, 87-99, and the real pages: mdn-elements and whatwg-parsing
   agree node for node; see runs.rs). The block's own inline content is first cut into runs at
   each in-flow block-level child (`<div>x</div>` between the text and the link leaves the
   link alone, c0; a hidden one does not cut, c2); so does any `<br>`, even inside a span or
   with `display:none` (#lt-br); only the link's run counts. Nothing inside a widget cuts the
   run, whether the widget weighs or not: a `display:block` or absolutely positioned span, or a
   `<br>`, inside a link or a `role=button` leaves the run whole (case d4, 2026-12-01; a
   `role=tooltip` is not a widget and its block child still cuts). It is split in
   two. Widget side: all text
   (hidden text too) inside any widget, composite or link role element that is inline-level,
   visible on screen (not transparent, hidden or moved off screen) and whose block is this
   block; a button's or checkbox's text weighs with the links, a tooltip's does not. Other
   side: rendered text outside such widgets and outside block-level descendants, and not
   transparent (`opacity:0` text does not count, `0.5` does; #lt-opacity). Only the text's
   element must be on screen: white space alone in an element counts (`abc<span> </span>def`
   is seven characters, also with `&nbsp;` or `aria-hidden`; not when the span is
   `display:none`, `visibility:hidden` or `opacity:0`), and so does the text of an element with
   `content-visibility:hidden` (cases d0 to d3). Each side is
   concatenated, white space collapsed and trimmed, and counted in characters; the link is
   tested when the other side is strictly longer (9 against 8 is tested, 8 against 8 is not).
   A link carrying another explicit role (`role="none"`, even where ignored) is NA (case 90).
   A link inside an element whose role has presentational children (a `<button>`) is NA
   (case 89, nested-interactive/25). An inline-block holding text is the block (case 87).
   Gap, not implemented: a link alone in an inline-block inside a paragraph of text is tested
   by the reference and reported bgOverlap; glance takes the inline-block as the block and
   finds it NA. The probe case was left out of the suite.

## Checks

### link-in-text-block-style (any)

Passes when the link differs from the surrounding text by a non-colour style **in its own
computed style**: any `text-decoration-line` other than none (underline, overline, line-through,
dotted underline, even with `text-decoration-color: transparent`, #01, #14, #26, #27, #28), a
`border-bottom` (or other border) (#07), an `outline` (#15), a different `font-weight` (#06),
`font-style` (#09), `font-size` (#10) or `font-family` (#lt-family), or a
`background-image` (#18). It does **not** pass for: underline inherited visually from a parent
`span` (#16), underline on a child `span` (#17), a `::after` bar (#35), `box-shadow`
(#lt-shadow), `letter-spacing` (#lt-letter), `text-transform` (#lt-upper), hover-only or
focus-only styles (#lt-hover, #lt-focus). `data` is null; `relatedNodes` = the block ancestor.
When it does not pass and the link's own `::before` or `::after` generates content (any
`content` but `none`/`normal`: `"x"`, `""`, even with `display:none`), it is **incomplete**
with `{"messageKey":"pseudoContent"}`; the node is then incomplete listing that check only
(#lt-pseudo-content; a passing colour check still passes, p7).

### link-in-text-block (any)

Compares the link with its block ancestor (the related node):

1. Text colours: WCAG contrast between the link's colour and the block's colour. If ≥
   `requiredContrastRatio` (default 3) → pass (#05: `#777` vs black 4.69 passes).
2. If the text colours are identical and `allowSameColor` (default true) → pass (#02, #06).
3. Otherwise compare the two resolved background colours; ≥ required → pass; else fail.
4. Fail data reports the comparison that failed **first in the order text then background**:
   - `{"messageKey":"fgContrast","contrastRatio":r,"requiredContrastRatio":3,"nodeColor":"#rrggbb","parentColor":"#rrggbb"}`
     when the text colours differ but too little (#03 `#333` vs `#000` → 1.66; #04 blue vs black
     → 2.44);
   - `{"messageKey":"bgContrast","contrastRatio":r,"requiredContrastRatio":3,"nodeBackgroundColor":"#rrggbb","parentBackgroundColor":"#rrggbb"}`
     when the text colours are the same but backgrounds differ too little (#08 yellow vs white
     → 1.07; #29 `#eee` → 1.16).
   - With `allowSameColor:false`, same colours fail as fgContrast with ratio 1 (#25).
5. Incomplete: when a background cannot be resolved the data is only a messageKey, reusing the
   color-contrast vocabulary: observed `{"messageKey":"bgGradient"}` for a gradient on the block (#19) and
   `{"messageKey":"bgOverlap"}` when a child element covers the link's text (#17, a child span).
   Also bgOverlap when a positioned box outside the link's ancestry and subtree holds the
   centre of the link's box, even a transparent one or one with `pointer-events:none`
   (cases 77, 81, 85, 86); a box over a corner only, or elsewhere, does not count (78, 79).
   Implemented without z-index: when the link is inside a positioned box only later boxes count.
   A link below or cut by the viewport passes (80, 82). Gap: on wiki-ww2 (fresh load,
   2026-12-01) the reference reports 406 links in the references and first paragraphs as
   bgOverlap, 51 as elmPartiallyObscuring and 1 as bgImage where glance passes. Scrolled into
   view each is topmost at its centre (1016 of the reference's 1102 undecided links; none is
   under a positioned box at the initial scroll), so the reference probably scrolls them under
   the page's sticky header. glance does not scroll the page, since that would change the
   user's page; the nodes are listed in conformance/real-pages/known.json.
   A related gap: when the reference's colour check is undecided and the style check passes,
   it lists only `link-in-text-block-style`; glance decides the colour check and lists both
   (506 links on wiki-ww2, 3 on whatwg-parsing).
6. `contrastRatio` uses the same two-decimal truncation as color-contrast (1.66 for #333/#000,
   true 1.665). Translucent parent colour is composited first (#lt-rgba passes).

Options (check `link-in-text-block`, via configure; supply both keys):
`requiredContrastRatio` (3; with 1.5 the `#555` link passes, #24), `allowSameColor` (true).

## Outcome

`any`: passes if either check passes. Violation when both fail (both listed, the colour check
first with data, then the style check). Incomplete when the colour check is incomplete and the
style check fails. Impact `serious`.

## Page facts needed

DOM (links, block ancestor, text lengths), ARIA role, Styles (color, background-color/-image,
text-decoration-line, border, outline, font-weight/style/size/family, display) of the link and
its block ancestor, Paint order / Boxes for the overlap incomplete.

## Black-box cases

| # | body | out | data / checks |
|---|---|---|---|
| 01 | `P(<a href="#">a link</a>)` | P | any: style rel p |
| 02 | `P(L(#000))` | P | any: link-in-text-block |
| 03 | `P(L(#333))` | V | fgContrast 1.66 node #333333 parent #000000; + style |
| 04 | `P(L(#0000ff))` | V | fgContrast 2.44 |
| 05 | `P(L(#777))` | P | colour check |
| 06 | `P(L(#000))` + `font-weight:bold` | P | both |
| 07 | + `border-bottom:1px solid` | P | both |
| 08 | `L(#000)` + `background:#ff0` | V | bgContrast 1.07 #ffff00 / #ffffff |
| 09 / 10 | + `font-style:italic` / `font-size:20px` | P | both |
| 11 | `<p>` holding only `L(#000)` | NA | |
| 12 | `<ul><li>` holding only a link | NA | |
| 13 | `<div>Some text L(#333) more text</div>` | V | fgContrast rel div |
| 14 | `text-decoration:overline` | P | both |
| 15 | `outline:1px solid` | P | both |
| 16 | `<span style="text-decoration:underline">L(#000)</span>` | P | colour only |
| 17 | `L(#000)` containing `<span style="text-decoration:underline">` | I | `{"messageKey":"bgOverlap"}` |
| 18 | `L(#333)` + 1px `background-image` underline | P | style only |
| 19 | `P(L(#333))` where p has `background-image:linear-gradient(#fff,#eee)` | I | `{"messageKey":"bgGradient"}` |
| 20 | `P(<span role="link" tabindex="0" style="color:#333">a link</span>)` | V | fgContrast |
| 21 | `<a>` without href | NA | |
| 22 | `display:none` link | NA | |
| 23 | `<p>Hi L(#333)</p>` | NA | short text |
| 24 | `requiredContrastRatio:1.5`, `L(#555)` | P | |
| 25 | `allowSameColor:false`, `L(#000)` | V | fgContrast 1 |
| 26-28 | dotted underline; transparent underline; line-through | P | both |
| 29 | `L(#000)` + `background:#eee` | V | bgContrast 1.16 |
| 30 / 31 | in `<h2>` / in `<td>` | V | fgContrast rel h2 / td |
| 32 | p `color:#333`, link `#000` | V | node #000000 parent #333333 1.66 |
| 33 | link holding only an `<img alt>` | NA | |
| 34 | `display:inline-block` link | NA | |
| 35 | `::after` 1px bar under link | P | colour only |
| lt-len | `<p>abc L</p>`, `abcd` → NA; `abcde`, 8, 19, 30 chars → V | | |
| lt-span | link inside `<span>` inside a long `<p>` | V | rel p |
| lt-flex | `<div style="display:flex">` with text and link | NA | |
| lt-li | `<li>Some longer words here L and more</li>` | V | rel li |
| lt-block | `display:block` link in a div | NA | |
| lt-hover / lt-focus | underline only on `:hover`; outline only on `:focus` | V | |
| lt-dark | p black bg white text, link `#ccc` | V | fgContrast 1.6 #cccccc/#ffffff |
| lt-rgba | p `rgba(0,0,0,.5)`, link `#000` | P | colour check |
| lt-shadow / lt-letter / lt-upper | box-shadow / letter-spacing / uppercase, same colour | P | colour only (style fails) |
| lt-family | `font-family:Courier`, same colour | P | both |

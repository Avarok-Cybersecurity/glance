# avoid-inline-spacing, css-orientation-lock, scrollable-region-focusable, meta-viewport

Notation: rules-visual-00-conventions.md. Inputs are body content unless a `head:` is given.

## avoid-inline-spacing

| Field | Value |
|---|---|
| impact / tags | `serious` / `cat.structure, wcag21aa, wcag1412, EN-301-549, EN-9.1.4.12, ACT` |
| default | enabled |
| WCAG / ACT | 1.4.12 Text Spacing (AA) / 24afc2 (letter-spacing), 9e45ec (word-spacing), 78fd32 (line-height) |
| checks | `all: [important-letter-spacing, important-word-spacing, important-line-height]` |

**Applicability.** Rendered elements that carry a `style` attribute (any declaration; a
`style="color:red !important"` element is tested, #ais-unrelated) and have visible text.
Styles from stylesheets are never considered (#ais-sheet NA). Hidden or empty elements: NA.
Text scrolled out of view inside an `overflow: auto|scroll` box (or the window) is still
reachable and applies, as does every ancestor with a `style` attribute that holds it
(#ais-scrolled-up; color-contrast/x-root-scrolled-*).
Only where the text is matters, not the styled element's own position: an element placed off
the page applies when its text is on it, and not when its own text is off it (#ais-off-page).
Media fallback content (no computed style, docs/spec/concepts-visibility.md) applies unless an
ancestor hides it; its spacing cannot be told, so a check whose property is declared
`!important` there is **incomplete** with `{"value":"","minValue":m}` (#ais-media-children).

**Checks.** Each check looks only at its property **in the style attribute** and only when it is
declared `!important`; without `!important` the check passes (#ais-plain). Value is converted
to em of the computed font size of the text the spacing reaches (the element's own text, else
the first descendant with text whose computed value is the same; reaching no text, the check
passes with null data: #ais-80-05, #ais-80-06) and compared with a minimum. A declared
`inherit`, `unset`, `revert` or `revert-layer` passes with the keyword as its value
(`{"value":"inherit","minValue":0.12}`, #ais-80-01..03); `initial` is judged (#ais-80-04):

| check | property | fails when the !important value is below | notes |
|---|---|---|---|
| important-letter-spacing | letter-spacing | 0.12 (em) | `normal` counts as 0 |
| important-word-spacing | word-spacing | 0.16 (em) | |
| important-line-height | line-height | 1.5 (× font size) | **only when the element's text spans more than one line**; single-line elements pass. Consecutive text runs overlapping by more than 2px share a line, and the overlap chains (20px font: line-height 20px is one line, 21px two; #ais-80-08..13) |

Data on a failing check, and on a passing check that evaluated a value:
`{"value":v,"minValue":m}`, v rounded to two decimals (2px at 16px → `0.13`; 3px → `0.19`;
20px line-height at 16px → `1.25`). Checks with no value to judge have null data. Check options
(see the public check-options doc) include `cssProperty`, `minValue`, `multiLineOnly`,
`normalValue`, `noImportant`, `absoluteValues`; the rule-level `cssProperties` option lists the
three properties.

**Outcome.** `all`: violation if any check fails; the violating node lists only failed checks.

**Page facts.** Inline style text with priorities, computed font-size, text boxes (line count),
visibility.

| # | style attribute on `<p>Text</p>` | out | data |
|---|---|---|---|
| ais-plain | `line-height:1.5` | P | all null |
| ais-1 | `line-height:1.5 !important` (single line) | P | |
| ais-ls | `letter-spacing:0.12em !important` / `0.1em !important` | P / V | `{value:0.12,minValue:0.12}` / `{value:0.1,…}` |
| ais-ws | `word-spacing:0.16em !important` / `2px !important` | P / V | `{value:0.13,minValue:0.16}` on V |
| ais-multi | `line-height:1 !important;letter-spacing:0 !important;word-spacing:0 !important` | V | letter `{0,0.12}`, word `{0,0.16}` (line-height passes: one line) |
| ais-normal | `letter-spacing:normal !important` | V | `{value:0,minValue:0.12}` |
| ais-lh-multi | `line-height:1 !important;width:50px` wrapping text | V | `{value:1,minValue:1.5}` |
| ais-lh-14 / 15 / 20px | `line-height:1.4` / `1.5` / `20px` !important, multi-line | V / P / V | 1.4 / 1.5 / 1.25 |
| ais-sheet | `head: <style>p{letter-spacing:0 !important}</style>` | NA | |
| ais-unrelated | `color:red !important` | P | |
| ais-hidden | `letter-spacing:0 !important;display:none` | NA | |

## css-orientation-lock

| Field | Value |
|---|---|
| impact / tags | `serious` / `cat.structure, wcag134, wcag21aa, EN-301-549, EN-9.1.3.4, RGAAv4, RGAA-13.9.1, experimental` |
| default | **off** (experimental) |
| WCAG / ACT | 1.3.4 Orientation (AA) / b33eff |
| checks | `all: [css-orientation-lock]`, option `degreeThreshold` (3) |

**Applicability.** Always one node: the document's `<html>` element.

**Check.** Reads the page's stylesheets (CSSOM). For every rule inside an `@media` block whose
query includes `orientation:portrait` or `orientation:landscape` (alone or combined, e.g. with
`min-width`) and that sets a rotation on an element via `transform` (`rotate()`, `rotateZ()`,
`rotate3d(0,0,1,a)`, `matrix()`) or the `rotate` property, compute the angle modulo 360. The
element is *locked* when the angle is within `degreeThreshold` of 90 or 270, strictly: 88, 92
fail; 87, 93-94, 273 pass; 180, 45 pass. Units deg, turn and rad all work; −90 and 450 fail.
The rule applies even when the targeted element is hidden.

- **fail**: at least one locked element; data null; `relatedNodes` = the elements matched by the
  locking selectors (`body`, `div`); when the rotated element is `html` itself, none.
- **pass**: stylesheets readable and nothing locked (rotation outside a media query passes).
- **incomplete**: no stylesheet could be read (page with no `<style>`, or an external sheet that
  failed to load). An inline `style` rotation does not count (incomplete when no sheet exists).
- `degreeThreshold:10` (supplied alone) did not make 94° fail: ambiguous (the option may need
  other keys or apply differently).

**Page facts.** Stylesheets (CSSOM incl. media queries, load failures), DOM to match selectors.

| # | head style | out |
|---|---|---|
| col-1 | `body{color:#000}` | P |
| col-2 | `@media (orientation:portrait){html{transform:rotate(90deg)}}` | V, no rel |
| col-3 | `@media screen and (orientation:landscape){body{transform:rotate(90deg)}}` | V rel body |
| col-4 | 92deg / 94deg / 45deg / 180deg / 87deg / 88deg | V / P / P / P / P / V |
| col-5 | `.r{transform:rotate(90deg)}` in landscape, `<div class=r>` | V rel div |
| col-6 | `matrix(0,1,-1,0,0,0)` / `0.25turn` / `rotateZ(270deg)` / `1.5708rad` / `-90deg` / `450deg` | V each |
| col-7 | `rotate:90deg` property; `rotate3d(0,0,1,90deg)` | V |
| col-8 | `(min-width:10px) and (orientation:landscape)` | V |
| col-9 | `body{transform:rotate(90deg)}` outside media | P |
| col-10 | no stylesheet; unloaded `<link rel=stylesheet>`; inline style rotate only | I |

## scrollable-region-focusable

| Field | Value |
|---|---|
| impact / tags | `serious` / `cat.keyboard, wcag2a, wcag211, wcag213, TTv5, TT4.a, EN-301-549, EN-9.2.1.1, EN-9.2.1.3, RGAAv4, RGAA-7.3.2` |
| WCAG / ACT | 2.1.1 Keyboard, 2.1.3 Keyboard (No Exception) / 0ssw9k |
| checks | `any: [focusable-content, focusable-element]` |

**Applicability.** Elements whose computed `overflow-x` or `overflow-y` is `auto` or `scroll`
and whose scroll size exceeds the client size, **and** that hold some text or image content
that is not visible without scrolling (content fully visible at the initial position is NA,
#srf-visible). `overflow:hidden` and `overflow:clip` are not scrollable (NA). Native controls
(`textarea`, `select`) and the document scroller are NA. A `listbox` controlled by a combobox
is NA. Horizontal overflow counts.

**Checks.** `focusable-element` passes when the scroller itself is in the tab order
(`tabindex>=0`, or `contenteditable`); `tabindex=-1` does not. `focusable-content` passes when
it contains a descendant in the tab order (a disabled control does not count); it is
**incomplete** when the only focusable descendants have `tabindex=-1` (relatedNodes = those).
Both data null.

**Outcome.** Pass if either passes; violation lists both; incomplete when focusable-content is
incomplete and focusable-element fails.

**Page facts.** Styles (overflow), Scroll (client vs scroll size), Boxes / text boxes of
descendants vs the scroller's client box, focusability, ARIA role.

| # | body (S = `style="height:50px;overflow:auto"`) | out |
|---|---|---|
| srf-1 | `<div S><div style="height:200px"></div><p>Text</p></div>` | V both checks |
| srf-2 | same + `tabindex="0"` on the div | P focusable-element |
| srf-3 | same + `tabindex="-1"` | V |
| srf-4 | `<a href>` first inside | P focusable-content |
| srf-5 | disabled `<button>` first inside | V |
| srf-6 | `<span tabindex="-1">` inside | I focusable-content rel span |
| srf-7 | 50px wide `overflow-x:auto` nowrap long text | V |
| srf-8 | `overflow:clip` / `overflow:hidden` | NA |
| srf-9 | contenteditable scroller | P focusable-element |
| srf-10 | `role=listbox` controlled by `role=combobox` input | NA |
| srf-11 | image below the fold | V |
| srf-visible | `<div S><p style="height:200px">Text</p></div>` (text visible) | NA |
| srf-empty-filler | `<div S>Text<div style="height:200px"></div></div>`: an element child (even empty, even `visibility:hidden`) of an element with its own text, leaving the box | V; NA when the child is `display:none`/`contents`, a grandchild, or the text is in a sibling element (`<span>Text</span><div …>`) |
| srf-content-kinds | an element wholly below the fold, alone | content (tested): `input` (not `type=hidden`), `button`, `textarea`, `select`, `img` (any alt), `svg`, `math`, `canvas`, `video`, `audio`, `iframe`, `object`, and any element whose role is `img`, `checkbox`, `slider`, `progressbar`, `meter`, `spinbutton`, `radio`, `scrollbar` or `textbox`; an explicit role decides alone (`<img role=presentation>`, `role="none presentation img"` NA). Hidden ones count (`visibility:hidden`; `display:none`, whose 0x0 box sits at the page origin outside the scroller). Not content: `embed`, `output`, `fieldset`, empty `details`, `hr`, `role=button`/`searchbox`/`combobox`/`switch`/`link`/`listbox`, an empty `tabindex` span. Checks as usual: an enabled checkbox P, a `tabindex=-1` control I |
| srf-nested | outer scroller containing an inner `tabindex=0` scroller | P (outer content, inner element) |
| srf-native | `<textarea>` / `<select multiple>` with overflow | NA |

## meta-viewport

| Field | Value |
|---|---|
| impact / tags | `moderate` / `cat.sensory-and-visual-cues, wcag2aa, wcag144, EN-301-549, EN-9.1.4.4, ACT, RGAAv4, RGAA-10.4.2` |
| WCAG / ACT | 1.4.4 Resize Text (AA) / b4f0c3 |
| checks | `any: [meta-viewport]`, option `scaleMinimum` (2) |

**Applicability.** Every `<meta name="viewport" content>` element in the document, in head or
body; each is a separate node.

**Check.** Parse `content` as comma- or semicolon-separated `key=value` pairs, case-insensitive,
whitespace around `=` ignored. Evaluated in source order, the first offending pair fails:
a non-empty `user-scalable` that is `no`, has no leading number (`foo`, `no1`) or whose number
lies strictly between -1 and 1 (`0`, `0.5`, `-0.5`); `yes`, `1`, `-1`, `1x` and `device-width`
pass (#mv-60-*). `maximum-scale` whose number is below `scaleMinimum` (0.5, 1, 1.0, 1.5 fail;
2, 5 pass), and a non-numeric value such as `yes` also fails; negative values pass;
`device-width` and `device-height` (any case) count as 10 for both keys. **Data on failure** is the offending pair
normalised to lowercase without spaces as a string, e.g. `"user-scalable=no"`,
`"maximum-scale=1.0"`. Pass data null. `scaleMinimum:5` made `maximum-scale=3` fail.

**Page facts.** Document (`meta` elements and their `content`).

| # | content | out | data |
|---|---|---|---|
| mv-1 | `width=device-width` | P | |
| mv-2 | `user-scalable=no` / `user-scalable=0` | V | `"user-scalable=no"` / `"user-scalable=0"` |
| mv-3 | `user-scalable=yes` / `=1` / `=device-width` | P | |
| mv-4 | `maximum-scale=1` / `1.5` / `0.5` / `yes` | V | the pair |
| mv-5 | `maximum-scale=2` / `5` / `-1` | P | |
| mv-6 | `initial-scale=1, maximum-scale=1.0, user-scalable=no` | V | `"maximum-scale=1.0"` |
| mv-7 | `user-scalable=no; maximum-scale=1` | V | `"user-scalable=no"` |
| mv-8 | `MAXIMUM-SCALE=1` / `user-scalable = no` | V | lowercased / spaces removed |
| mv-9 | none present | NA | |
| mv-10 | in body | V | |
| mv-11 | two metas, second `maximum-scale=1` | V + P | target `meta[content="…"]` per node |

# color-contrast (2 of 3): shadows, pseudo-elements, options, messageKeys

Notation: rules-visual-00-conventions.md; cases in rules-visual-color-contrast-3.md.

## Text shadows (observed, Chromium, 16px Arial unless stated)

Single shadow `0 0 <blur> #000` on white text over a white page:

| blur | result | bgColor | shadowColor | contrastRatio | messageKey |
|---|---|---|---|---|---|
| 0 | shadow ignored | `#ffffff` | — | 1 | `equalRatio` (I) |
| 0.5px | outline | `#ffffff` | `#929292` | 3.12 | `fgOnShadowColor` (V) |
| 1px | outline | `#ffffff` | `#999999` | 2.84 | `fgOnShadowColor` (V) |
| 1.6px, 1.7px | outline | `#ffffff` | `#a1a1a1`, `#a2a2a2` | 2.59, 2.55 | `fgOnShadowColor` (V) |
| 2px, 3px | outline | `#ffffff` | `#a5a5a5`, `#afafaf` | 2.45, 2.2 | `fgOnShadowColor` (V) |
| 3.2px, 3.3px | background | `#b0b0b0`, `#b1b1b1` | — | 2.16, 2.14 | null (V) |
| 4px, 5px, 6px | background | `#b6b6b6`, `#bdbdbd`, `#c2c2c2` | — | 2.02, 1.87, 1.78 | null (V) |

Rules inferred from the table:

1. **Outline vs background.** The shadow is an *outline* when `blur / 2 < shadowOutlineEmMax ×
   font-size` (strict). Default 0.1em = 1.6px at 16px: blur 3px (1.5) is an outline, blur 3.2px
   (exactly 1.6) is already background. With `shadowOutlineEmMax: 1`, a 6px blur is an outline
   (#65, `shadowColor #c2c2c2`). The halving matches the CSS definition of blur radius as twice
   the Gaussian standard deviation (CSS Backgrounds 3, box-shadow).
2. **Shadow colour.** The effective shadow is the shadow colour at alpha
   `a ≈ 0.185 / (blur/fontSize + 0.4)`, composited over the background. This is an empirical
   fit to the recorded points (max error one 8-bit step), not a published formula: blur/size
   0.031 → a 0.43, 0.0625 → 0.40, 0.125 → 0.35, 0.1875 → 0.31, 0.25 → 0.29, 0.375 → 0.24,
   0.5 → 0.20. Two identical shadows composite twice (#80: two 1px shadows → `#5c5c5c`, i.e.
   alpha 0.64 = 1 − 0.6²).
3. **Outline evaluation.** With an outline shadow the ratio reported is between fg and
   `shadowColor` (#29: white vs `#999999` = 2.84), `bgColor` stays the page background, and:
   - if fg-vs-shadow passes, the node passes and data includes `shadowColor` (#80, #sh-4dir);
   - if fg-vs-shadow fails but fg-vs-bg would also fail with ratio > 1: plain fail, `messageKey`
     null, `shadowColor` present (#79: `#777` on white with `#cfcfcf` shadow);
   - if fg-vs-shadow fails and fg-vs-bg is 1:1: `messageKey:"fgOnShadowColor"` (#29);
   - if the shadow sits between fg and a dark bg and fails against fg while bg also fails:
     `messageKey:"shadowOnBgColor"`, ratio reported is fg-vs-bg (#81: `#333` on black, white 1px
     shadow → shadowColor `#666666`, ratio 3.65).
4. **Background shadow.** A blurred-wide shadow is composited into the background (#30 6px →
   bgColor `#c2c2c2`; #sh-big `3px 3px 8px` → `#cbcbcb`).
5. **Offsets.** `1px 1px 0` (offset in both axes, no blur) on `#ccc` text → `incomplete`
   `{"messageKey":"complexTextShadows"}` (#31). `1px 0 0` (one axis) on white text is ignored
   (equalRatio, #sh-offset). Four one-axis 1px shadows (a CSS outline idiom) pass with
   bgColor `#8a8a8a`, shadowColor `#4b4b4b`, ratio 8.79 (#sh-4dir). `2px 2px 1px` reports
   `shadowColor:"#ffffff"` and equalRatio (#sh-offset). Offset handling is the least
   certain area of this rule: implementers should match the recorded fixtures exactly.

## Pseudo-elements

- A `::before`/`::after` box with a non-transparent background that overlaps the element by at
  least `pseudoSizeThreshold` (default 0.25) of the element's area makes the node `incomplete`
  `{fontSize, fontWeight, messageKey:"pseudoContent", expectedContrastRatio}` with
  `relatedNodes` = the element (#32 full cover, #94 30% cover). 20% cover and a 4×4px pseudo are
  ignored (#95, #33).
- `pseudoSizeThreshold: 0.001` did **not** make the 4×4px pseudo count (#64): ambiguous; the
  threshold may be applied to a different area measure. `ignorePseudo:true` suppresses the
  incomplete and judges the text normally (#63).
- A pseudo-element that only adds text (`content:"Note: "`) with its own colour is not evaluated
  separately and does not affect the host (#93).

## Options (check options of `color-contrast`, set through `axe.configure`)

All defaults must be supplied when configuring (see conventions). Defaults observed to work:
`{ignoreUnicode:true, ignoreLength:false, ignorePseudo:false, boldValue:700, boldTextPt:14,
largeTextPt:18, contrastRatio:{normal:{expected:4.5}, large:{expected:3}},
pseudoSizeThreshold:0.25, shadowOutlineEmMax:0.1, textStrokeEmMin:0.03}`. (The public docs list
the `large.expected` default as 4.5; the observed behaviour is 3.)

| Option | Effect observed | Case |
|---|---|---|
| `ignoreUnicode` (true) | when false, symbol-only text is measured; `→` then hits the length rule (`shortTextContent`); emoji-only text stays inapplicable | #61 |
| `ignoreLength` (false) | when false, text of exactly one character is `incomplete` `shortTextContent` with full colour data; when true it is judged normally (V) | #25, #62; two characters already judged normally (#68) |
| `ignorePseudo` (false) | true disables the pseudoContent incomplete | #63 |
| `boldValue` (700) | weight threshold for "bold"; 600 made weight 600 bold → 3:1 | #55 |
| `boldTextPt` (14) | bold size threshold; 12 made 16px bold large | #57 |
| `largeTextPt` (18) | size threshold; 12 made 16px large | #56 |
| `contrastRatio.normal/large.expected` | replaces 4.5 / 3; reported in `expectedContrastRatio` | #58 |
| `contrastRatio.*.minThreshold` | ratio below it → pass with `{contrastRatio:<raw>}` | #59 |
| `contrastRatio.*.maxThreshold` | ratio above it → same | #60 |
| `shadowOutlineEmMax` (0.1) | see Text shadows rule 1 | #65 |
| `textStrokeEmMin` (0.03) | stroke must be at least this many em to replace fg | #66, #98, #99 |
| `pseudoSizeThreshold` (0.25) | see Pseudo-elements | #64, #94, #95 |
| `noScroll` | accepted; no observable difference in the recorded cases (page below the fold and a scrolled-away scroller both unchanged) | #74, #74b |

## messageKey values provoked (outcome `I` unless noted)

| messageKey | Provoked by | Data has colours? |
|---|---|---|
| `null` | ordinary failure (V) | yes |
| `bgImage` | background-image url on the element or an ancestor/under-layer | no (ratio 0) |
| `bgGradient` | gradient background | no |
| `imgNode` | `<img>` under the text; SVG `<text>` | no |
| `bgOverlap` | positioned box painted over the element's box; listbox `select` (#a6) | no |
| `elmPartiallyObscured` | text scrolled out of view inside a scroll container | no |
| `pseudoContent` | large painted pseudo-element | no ratio key |
| `equalRatio` | fg and bg identical (ratio 1) | yes |
| `shortTextContent` | one-character text (default) | yes |
| `nonBmp` | text consisting only of symbols / private-use characters | messageKey only |
| `complexTextShadows` | two-axis offset shadow without blur | messageKey only |
| `fgOnShadowColor` | outline shadow fails against white-on-white fg (V) | yes + shadowColor |
| `shadowOnBgColor` | outline shadow fails against dark bg (V) | yes + shadowColor |

Not provoked despite attempts (may exist): a key for foreground alpha over unknown backgrounds
(#78 gave `bgImage`), a key for an element partially outside the viewport (#104, #o-offscreen
gave plain results), and a colour-parse failure (modern colour syntaxes all resolved).

## Ambiguities to resolve on fixtures

1. Offset-shadow handling (rule 5 above) and the shadow alpha model, which is a curve fit.
2. Which overlaps count: a small black box over part of the text line was ignored (#44, #101),
   while a transparent box exactly over the text box triggered `bgOverlap` (#16).
3. Fixed overlays above the text are ignored (#82, #83): implementers should reproduce this,
   not "fix" it, if byte-compatibility is the goal.
4. `relatedNodes` empty while bg resolves white for text overflowing a short dark parent (#45).

# color-contrast (3 of 3): black-box cases

Wrapper: the default from rules-visual-00-conventions.md (body 16px/1.4 Arial, black on white,
margin 8px). Shorthand in the result column: `fg/bg/ratio/size/weight/exp/key` = `fgColor`,
`bgColor`, `contrastRatio`, the px part of `fontSize`, `fontWeight` (`n`/`b`), the number in
`expectedContrastRatio`, `messageKey` (omitted when null or absent). `rel` = relatedNodes.
All violating and incomplete nodes report impact `serious`. Options cases use the full default
option object with the named key changed (file 2). Target is `p` unless noted.

## Ratios, sizes, weights

| # | body | out | result |
|---|---|---|---|
| 01 | `<p style="color:#777">Some text here</p>` | V | #777777/#ffffff/4.47/16px/n/4.5 rel body |
| 02 | same, `#767676` | P | 4.54 |
| 03 | `#949494`, `font-size:24px` | P | 3.03/24px/exp 3 |
| 04 | `#949494`, 23.9px | V | 3.03, size `17.9pt (23.9px)`, exp 4.5 |
| 05 | `#949494`, 18.67px bold | P | `14.0pt (18.67px)`/b/exp 3 |
| 06 | `#949494`, 18.6px bold | V | `14.0pt (18.6px)`/b/exp 4.5 |
| 07 | `#949494`, 19px, weight 600 | V | n/exp 4.5 |
| 08 | `#999`, 24px | V | 2.84/exp 3 |
| 51 | `color:rgb(100,125,102)` (true ratio 4.4995) | V | #647d66/4.49 |
| 52 | `rgb(102,120,146)` (4.50006) | P | 4.5 |
| 53 | `rgb(101,119,156)` (4.4947) | V | 4.49 |
| 54 | three p, 19px `#949494`: weight 700, weight 800, `<b>` inner | P×3 | b/exp 3 (third target `b`) |
| 102 | `#949494`, `font-size:1.5em` | P | `18.0pt (24px)`/exp 3 |
| 46 | `hsl(0,0%,46%)` and `gray` | P, V | #757575 4.6; #808080 3.94 |
| 70-72 | `oklch(0.6 0 0)`, `color(display-p3 .5 .5 .5)`, `color-mix(in srgb,#000 50%,#fff)` | V | all #808080/3.94 |
| 86 | rule `color-contrast-enhanced`: `#767676`, `#595959` | V, P | exp 7; 4.54 fails, 7 passes |

## Opacity and alpha

| # | body | out | result |
|---|---|---|---|
| 09 | `<p style="opacity:.5">` black text | V | fg #808080/3.94 |
| 10 | `color:rgba(0,0,0,.4)` | V | fg #999999/2.84 |
| 11 | `<div style="opacity:.3"><p>` | V | fg #b3b3b3/2.09 |
| 12 | `<div style="background:rgba(0,0,255,.5)"><p style="color:#fff">` | V | #ffffff/#8080ff/3.25 rel div, body |
| o-fg-alpha | div `rgba(0,0,0,.5)` bg, p `rgba(255,255,255,.5)` | V | #c0c0c0/#808080/2.17 rel div, body |
| o-op-0 | `opacity:0` | NA | |
| o-op-.05 | `opacity:.05` black | V | #f2f2f2/1.11 |
| o-a-.01 | `color:rgba(0,0,0,.01)` | V | #fcfcfc/1.02 |
| 23 | `color:#fff` on white | I | 1, key equalRatio |
| 24 | `color:transparent` | I | #ffffff/#ffffff/1 equalRatio |
| 92 | `color:transparent;text-shadow:0 0 0 #000` | P | fg #000000/21 |

## Backgrounds, overlap, images

| # | body | out | result |
|---|---|---|---|
| 13 | `<div style="background:#fff url(data:image/png…)"><p style="color:#777">` | I | ratio 0, bgImage, rel div |
| 14 | div `linear-gradient(#fff,#000)` | I | bgGradient, rel div |
| 78 | data-URI image div, p `rgba(0,0,0,.5)` | I | bgImage |
| a10 | body background with data-URI image | I | bgImage rel body |
| 15 | `position:relative` div; p; abs div 300×40 `#ccc` at 0,0 after it | I | bgOverlap, no rel |
| 16 | same, abs div without background | I | bgOverlap |
| o-abs-under | relative z0 wrapper; abs black div `z-index:-1` before p | I | bgOverlap |
| 84 | relative wrapper; abs `inset:0` black `z-index:-1` sibling before p | P | #777777/#000000/4.68 |
| 17 | abs `<img>` 300×60 under relatively positioned p | I | imgNode rel img |
| 48 | `<svg><text fill="#ccc">` | I | imgNode rel svg, target `text` |
| 42 | body `#222`, p `#444` | V | #444444/#222222/1.63 |
| 43 | div #000 > div #333 > p #555 | V | bg #333333/1.69 rel `div > div` |
| 85 | `html{background:#000}body{background:transparent}`, p #444 | V | bg #000000/2.15 rel html |
| 77 | `<p>Text <span style="background:#000;color:#555">` | V, P | span #555555/#000000/2.81 rel span; p 21 |
| 44 | 30×20 black abs box over part of a text line | V | treated as white bg, 4.47 |
| 101 | 50×20 black box beside an inline-block p | V | white bg |
| 103 | 60×30 black flex box, p pulled up over it | V | white bg |
| 45 | div black height 10px, p line-height 40px | V | white bg, no rel |
| o-child-out | p (relative) in black div; abs span 30px below | V, P | span white/4.47 no rel; p #000000/4.68 |
| o-float | 100×40 black float beside p | V | white bg |
| 91 | `display:contents` div with black bg around p | V | white bg |
| 82 | fixed `inset:0` `rgba(0,0,0,.5)` overlay after p | V | ignored: white bg 4.47 |
| 83 | fixed opaque white overlay | V | ignored |
| 34 | parent `filter:invert(1)` | V | ignored: #777777/#ffffff |
| 35 | black div, p `mix-blend-mode:difference` | P | ignored: #777777/#000000 |

## Visibility, scroll, disabled, applicability

| # | body | out | result |
|---|---|---|---|
| 18 / 19 | disabled `<button>`; `aria-disabled="true"` button | NA | |
| 20 | `<label for=i>` + disabled `<input id=i>` | NA | |
| o-label / o-fieldset / o-select | wrapping label of disabled input; disabled fieldset; disabled select | NA | |
| o-roles | `role=button aria-disabled=true` div; span inside `role=group aria-disabled=true` | NA | |
| 21, 22 | `visibility:hidden`; 1px clip sr-only | NA | |
| 37, a2 | `position:absolute;left:-2000px`; `text-indent:-9999px` | NA | |
| a3, a4 | parent `opacity:0`; parent `height:0;overflow:hidden` | NA | |
| o-scroll-clip | 30px overflow-hidden black div with three 20px lines | NA | |
| 87, 88 | `font-size:0`; whitespace-only p | NA | |
| 90 | text inside `inert` div | NA | |
| 50 | `aria-hidden="true"` p `#ccc` | V | 1.6 |
| 36 | 2000px spacer then p `#777` | V | 4.47 (below fold still tested) |
| 73 | 50px `overflow:auto` div, 200px spacer, p | I | ratio 0 elmPartiallyObscured rel body |
| o-scroll-vis | p visible at top of a 100px scroller | V | 4.47 |
| 75 | p partly clipped by `height:10px;overflow:hidden` | V | 4.47 |
| 104 | `position:fixed;left:1270px` nowrap text half off-screen | V | 4.47 no rel |
| o-offscreen | `position:absolute;left:-30px` | V | 4.47 |
| a1 | `<div style="color:#ccc"><p style="color:#000">` | P | only p tested |
| a5 | open shadow root containing `<p style="color:#ccc">` | V | target `[["#h","p"]]` |
| a6 | `<select size=3 style="color:#aaa">` | I | target select, bgOverlap |
| a7 | `<button style="color:#aaa;background:#fff;border:1px solid">` | V | 2.32/13.3333px rel button |
| a8, a9 | `role=img aria-label` div with text; contenteditable div | V | tested as text |
| 38 | `<input style="color:#aaa" value=…>` | V | #aaaaaa/#ffffff/2.32 13.3333px rel input |
| 39 | textarea, select `#aaa` | V×2 | rel each control |
| 40 | `<input placeholder=…>` | P | fg #000000 (own colour) |
| 89 | input button/submit `#aaa` | V×2 | bg #efefef/2.02 rel input |
| 47 | bordered empty div | NA | |

## Text length and Unicode

| # | body (`#ccc` text) | out | result |
|---|---|---|---|
| 25 | `x` | I | colours + shortTextContent |
| 68, 69 | `ab`; `abc`; `a b` | V | judged normally |
| 26, u-star, u-math | `→`; `★★★`; `∑∫` | I | `{"messageKey":"nonBmp"}` only |
| 27 | U+E000 | I | nonBmp |
| 28 | `😀` | NA | |
| u-punct | `!?` | NA | |
| u-mixed | `Next →`, `12`, `Ωμέγα`, `漢字`, `— …` | V | judged normally |
| 61 | `→` with `ignoreUnicode:false` | I | shortTextContent with colours |
| 62 | `x` with `ignoreLength:true` | V | 1.6 |

## Shadows, stroke, pseudo-elements, options

| # | body | out | result |
|---|---|---|---|
| 29 | `#fff`, `text-shadow:0 0 1px #000` | V | #ffffff/#ffffff/2.84 fgOnShadowColor shadowColor #999999 |
| 30 | `0 0 6px #000` | V | bg #c2c2c2/1.78 |
| 31 | `#ccc`, `1px 1px 0 #000` | I | complexTextShadows only |
| 79 | `#777`, `0 0 1px #888` | V | 4.47, shadowColor #cfcfcf, key null |
| 80 | `#fff`, two `0 0 1px #000` | P | 6.7, shadowColor #5c5c5c |
| 81 | black div, p `#333`, `0 0 1px #fff` | V | #333333/#000000/3.65 shadowOnBgColor shadowColor #666666 rel div |
| sh-4dir | `#fff`, ±1px x and y shadows, no blur | P | bg #8a8a8a/8.79 shadowColor #4b4b4b |
| sh-offset | `#fff`, `1px 0 0 #000` / `2px 2px 1px #000` | I | equalRatio (second has shadowColor #ffffff) |
| sh-big | `#fff`, `3px 3px 8px #000` | V | bg #cbcbcb/1.62 |
| 41 | `#fff`, `-webkit-text-stroke:2px #000`, 24px | P | fg #000000/21/exp 3 |
| 67 | `#777`, stroke 0.5px, 24px | P | fg #777777/4.47/exp 3 |
| 98 / 99 | `#fff`, stroke 0.72px / 0.70px at 24px | P / I | fg #000000 / equalRatio |
| 100 | `#fff`, stroke 2px `rgba(0,0,0,.5)` 24px | P | fg #808080/3.94 |
| 32 | `::before` abs `inset:0` `#eee` z -1 | I | pseudoContent rel p |
| 94 / 95 | `::before` 30% / 20% width full height `#eee` | I / V | pseudoContent / 4.47 |
| 33 | `::after` 4×4 black | V | 4.47 |
| 93 | `::before{content:"Note: ";color:#ccc}` | P | 21 |
| 55-57 | `boldValue:600` (w600 19px); `largeTextPt:12` (16px); `boldTextPt:12` (16px bold) | P | exp 3 each |
| 58 | `contrastRatio.normal.expected:7`, `#767676` | V | exp 7 |
| 59 | `normal.minThreshold:2`: `#ccc` and `#aaa` | P, V | `{"contrastRatio":1.6059285649300714}`; 2.32 |
| 60 | `normal.maxThreshold:4`: `#777` and `#aaa` | P, V | `{"contrastRatio":4.478089453577214}`; 2.32 |
| 63, 64 | `ignorePseudo:true` on #32; `pseudoSizeThreshold:0.001` on #33 | V | 4.47 |
| 65 | `shadowOutlineEmMax:1` on #30 | V | fgOnShadowColor shadowColor #c2c2c2 1.77 |
| 66 | `textStrokeEmMin:1` on #41 | I | equalRatio |
| 74, 74b | `noScroll:true` on #73 and #36 | I, V | unchanged |
| config-partial | configure with only `{boldValue:600}` | I | none:`error-occurred` |

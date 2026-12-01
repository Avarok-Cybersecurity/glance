# target-size (2 of 2): black-box cases

Wrapper: default body wrapper plus `button{all:unset;display:inline-block;background:#ddd;
box-sizing:border-box}` and `.a{position:absolute}`. `B(x,y,w,h)` is an absolutely positioned
button at left x, top y, size w×h (px). Shorthand: `ts{W×H}` = target-size data
`{"minSize":24,"width":W,"height":H}`, `to{C}` = target-offset `{"closestOffset":C,
"minOffset":24}`. Targets are `#x`/`#y` ids unless noted. Impact on V/I nodes: `serious`.

| # | body | out | checks |
|---|---|---|---|
| 01 | `B(10,10,24,24)` | P | ts{24×24}; to{24} |
| 02 | `B(10,10,23.9,24)` | P | to{24} only (size failed) |
| 03 | `B(10,10,20,20)` alone | P | to{24} |
| 04 | `B(10,10,20,20)#x` `B(32,10,20,20)#y` | V, V | ts{20×20}; to{20} rel the other |
| 05 | same, y at left 34 (centres 24 apart) | P, P | to{24} |
| 06 | y at left 33 | V, V | to{22} |
| 07 | `B(10,10,10,10)#x`, `B(25,0,30,30)#y` | V, P | x: ts{10×10} to{20} rel y; y: ts{30×30} to{24} |
| 08 | `B(10,10,40,40)#x`, `B(30,30,40,40)#y` (y on top) | V, P | x: ts partiallyObscured 20×40 rel y; to{20} rel y |
| 09 | `B(10,10,40,40)#x`, `B(15,15,10,10)#y` with `z-index:-1` (under x) | P, P | y: `{"messageKey":"obscured"}` rel x; to{24} |
| 09b | same without z-index (y on top) | V, P | y: ts{10×10} to{10} rel x; x: ts{40×25} rel y |
| 10 | 40×40 `div role=button tabindex=0` containing a 10×10 `<a href>` | P, P | div ts{40×40}; a to{24} |
| 11 | `<p>Text with an <a href="#">inline link</a> in it.</p>` | NA | |
| 12 | lone 10×10 abs `<a href>` | P | to{24} |
| 13 | lone checkbox (13×13) | P | to{24} |
| 14 | two checkboxes at left 10 and 25 | V, V | ts{13×13}; to{6} |
| 15 | disabled 10×10 button | NA | |
| 16 / 16b | `display:none` button / `visibility:hidden` x next to y | NA / y P | y: to{24} (hidden x not a neighbour) |
| 17 | 10×10 `div role=button tabindex=-1` | P | to{24} |
| 18 / 19 / 20 | `tabindex=0` div no role / `role=button` no tabindex / `onclick` div | NA | |
| 21 | 30×30 button with a translucent non-target div over its top 20px | P | ts{30×30} |
| 22 | `B(10,10,30,30)#x`, `B(10,30,30,30)#y` | V, P | x: partiallyObscured 30×20 rel y; to{20} |
| 23 | text `<input>` 100px wide (renders 108×24), `<select>` 18px high | P, P | input ts{108×24}; select to{24} |
| 24 | two radios 20px apart vertically | V, V | ts{13×13}; to{16} |
| 25 | 10×10 button below the fold of a 40px scroller | P | to{24} |
| 26 | `B(10,10,24,24)` with minSize 30, minOffset 30 | P | to{30} (minOffset:30) |
| 27 | 24×24 block link with a 10×10 svg inside | P | ts{24×24} |
| 28 | `<summary>` 8px font | P | to{24} |
| 29 | `<area>` in an image map | NA | |
| 30 | three 16×16 buttons, centres 24 apart | P×3 | to{24} |
| 31 / 32 | 30×30 / 10×10 button under a full white non-target div | P | `{"messageKey":"obscured"}` rel div |
| 33 | `B(10,10,20,20)#x`, `B(32,10,20,20)#y tabindex=-1` | I, I | x: to nonTabbableNeighbor {20} rel y; y: ts{20×20} to{20} rel x |
| 34 / 35 | neighbour is a `tabindex=0` no-role div / a plain div | P | to{24} |
| 36 | 10×10 link inside a 60×60 button | P, P | button ts{60×60}; link to{24} |
| 37 | `B(10,10,20,20)`, `B(32.6,10,20,20)` | V, V | to{21.2} |
| 38 | `B(10,10,20,20)`, `B(30,30,20,20)` (diagonal) | P, P | to{24} |
| 39 | inline-block 10×10 link in a sentence | NA | |
| 40 | `<ul>` of two 10px links, no list style | V, V | ts{18.9×11} / ts{18.3×11}; to{20.8} |
| 41 | 10×30 block link with long nowrap text overflowing | P | to{24} (no overflow key) |
| 42 | 6×5 grid of 10×10 buttons, pitch 15 | V×30 | ts{10×10}; to{6}; rel = all neighbours within reach (3 to 8) |
| 43 | 30×30 button clipped by a 15px-wide overflow-hidden parent | P | ts{30×30} (clipping ignored) |
| 44 | 10×10 `<button tabindex=-1>` alone | P | to{24} |
| 45 / 46 | contenteditable div / 10×10 iframe | NA | |
| 47 | range input 100×10, color input 20×20 | P, P | to{24} |
| 48 | `B(10,10,10,10)#x aria-hidden`, `B(22,10,10,10)#y` | y V | ts{10×10}; to{0} rel x |
| 49 | two 24×24 touching | P, P | ts{24×24}; to{24} |
| 50 | `B(10,10,10,10)#x`, `B(15,15,40,40)#y` on top | V, P | x: ts{10×10}; to{5} rel y |
| 51 | `B(10,10,10,10)#x tabindex=-1`, `B(22,0,40,40)#y` | I, P | x: ts{10×10}; to{14} rel y |
| 52 | `B(10,10,30,30)#x`, `B(10,25,30,30)#y tabindex=-1` on top | I, P | x: ts partiallyObscuredNonTabbable 30×15 rel y; to nonTabbableNeighbor {15} rel y |
| 53 | 10×10 link containing a 40×40 image | P | to{24} |
| 54 | 60×60 button under twelve 8×8 buttons | V×13 | big: partiallyObscured 60×22 rel all 12; to{0}; small: to{4} or {0} |
| 55 | `B(10,10,40,40)#x`, `B(30,10,40,40)#y tabindex=-1` | I, P | x: partiallyObscuredNonTabbable 20×40; to nonTabbableNeighbor {20} |
| 56 | two 10×10, centres 24 apart | P, P | to{24} |
| 57 | 10×10 `span role=link tabindex=0` | P | to{24} |
| 58 | `<label>` with checkbox and text | NA | |
| 59 | 10×10 `role=checkbox tabindex=0` | P | to{24} |
| 60 | two 10×10 tabs, second `tabindex=-1`, centres 12 apart | I, I | first: to nonTabbableNeighbor {0}; second: ts{10×10}, to{0} |

## Ambiguities

1. "Inline in a sentence" detection: pinned by case 94 (part 1, Applicability 3).
2. Content overflowing a target (#41, #53) showed no messageKey there because those targets pass
   on spacing; it does where neither check passes (`contentOverflow`, part 1, cases 97 to 100).
3. Why a target under another (#09 with `z-index:-1`) counts as obscured while the covering
   target's size is not reduced by it: consistent with "only elements painted above reduce".

## Conformance cases 86–96 (black-box, 2026-11-30)

| Case | Pins |
|---|---|
| 86-nested-targets | a widget that is all of a link's content is not its neighbour nor its cover |
| 87-nested-in-text | the same, inside running text |
| 88-same-destination | links to one resolved URL ignore each other; empty, `#` and `javascript:` links do not |
| 89-small-inside-big | a small target on a big one: pruned pieces and the descendant-cover rule |
| 90-worst-free-piece, 91-best-free-piece | which piece the size check measures |
| 92-edge-and-circle | circle versus edge for small and large neighbours; every centre of the unpruned splitting |
| 93-wrapped-inline | a wrapped link measures from, and is measured to, its line boxes |
| 94-inline-own-line | the inline exception is decided between `<br>`s, not per soft line |
| 95-target-roles | composite roles, `tabpanel`, and `<svg>` subtrees are not targets |
| 96-every-cover | a wholly covered target relates every cover, in document order |
| 97-content-overflow | descendants that make a target undecidable: any edge, sub-pixel, clipped by the target, nested, through `display:contents`, SVG |
| 98-content-overflow-not-counted | hidden, transparent, clipped-away, zero-area, text and off-page content does not count |
| 99-content-overflow-precedence | a large free target passes; overflow outranks `obscured` and `partiallyObscured`; a lone target passes on spacing; untabbable lists both checks |
| 100-content-overflow-cells | the 200px cells, the one-pixel end rule, and the fixed layer |
| 101-large | ten times the minimum both ways passes as `large` before covers, neighbours, overflow and the tab order; one-decimal rounding; partly off screen still counts |
| 102-large-options | the `large` threshold follows `minSize` and `minOffset` separately |
| 103-covers, 104-covers-measured | non-target boxes over a target split it for the offset check: a box between two targets, another target's wrapper (light and shadow), a box under the target (does not), a strip left beside a neighbour; 104 measures with `minSize` 1000 |
| 105-covers-wrappers-and-children | a wrapper with margins in a positioned container; a focusable child and a nested target split their parent, a plain child does not |

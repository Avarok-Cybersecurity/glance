# target-size (1 of 2): metadata, applicability, checks, geometry

Notation: rules-visual-00-conventions.md. Cases in rules-visual-target-size-2.md. Fixtures use
`button{all:unset;display:inline-block;background:#ddd;box-sizing:border-box}` and
absolutely positioned elements `B(x,y,w,h)` = `<button style="position:absolute;left:x;top:y;
width:w;height:h">b</button>` so that geometry is exact.

## Metadata

| Field | Value |
|---|---|
| id | `target-size` |
| impact | `serious` |
| tags | `cat.sensory-and-visual-cues, wcag22aa, wcag258, EN-301-549v4, EN-9.2.5.8` |
| enabled by default | **no** (`wcag22aa` rules are not in the default run; it runs when selected by id or tag) |
| WCAG | 2.5.8 Target Size (Minimum), level AA |
| ACT | none listed |
| checks | `any: [target-size, target-offset]` |

Check options (via configure): `target-size {minSize: 24}`, `target-offset {minOffset: 24}`.

## Applicability (observed)

`#NN` names a recorded case in part 2; "case NN" names
`conformance/cases/target-size/NN-*.html`, listed at the end of part 2.

A node is a **target** (and is tested) when all hold:

1. It has a widget role (button, link, checkbox, radio, tab, textbox, combobox/select, slider
   etc.: native `button`, `a[href]`, `input` of all tested types, `select`, `summary`,
   `role=link|button|checkbox|tab` elements), **and** it is focusable: natively, or via
   `tabindex` (any value, including `-1`, #17, #44). `role=button` without tabindex (#19), a
   `tabindex=0` div with no role (#18), an `onclick` div (#20), `contenteditable` (#45),
   `iframe` (#46) and `area` (#29) are NA. Of the composite roles only `listbox` and
   `combobox` make targets; `tablist`, `grid`, `menu`, `menubar`, `radiogroup`, `tree`,
   `treegrid` and `tabpanel` do not (case 95). Nothing inside an `<svg>` is a target, a
   `foreignObject` subtree included (case 95).
2. It is not disabled (#15) and is rendered (`display:none` NA, #16; `visibility:hidden` is not
   itself tested, #16b). `aria-hidden="true"` targets are not tested (#48) but still act as
   neighbours of other targets.
3. It is not an **inline target in a sentence**: a link inside running text (#11), an
   inline-block link in text (#39) and a checkbox inside a `<label>` with text (#58) are NA.
   Links that are the only content of block list items are tested (#40). The test: the
   target is inline-level and its block container holds rendered text, not inside a target or
   form control, between the same two `<br>`s as the target. A `<br>` sets a link off from
   the text (tested); a soft line wrap does not (case 94).
4. Fully obscured targets are still applicable: they pass with `messageKey:"obscured"` (below).

Neighbours considered for offsets are other targets (including tabindex -1 and aria-hidden
ones); non-target elements (a plain `div`, a `tabindex=0` div with no role) are ignored as
neighbours (#34, #35) but can obscure a target. Two targets ignore each other, as neighbours
and as covers, when one is all of the other's content (every element down the chain has one
child element and no text; case 86) or both are `<a>` links to the same resolved URL (an empty
`href`, one ending in `#` or a `javascript:` one has no destination; case 88). A descendant
covers its ancestor only when it is itself a target.

Two observations from `integration-fixtures.md` §6 (black-box, 2026-11-30): the widget role may
come from a custom element's ElementInternals role when the page exposes it (`api-frames.md`), so
a focusable custom element with an internals `button` role is a target and a neighbour, and with
the internals hidden it is neither; and neighbours and obscuring targets are taken from the whole
page, not only the context (a 10x10 in-context target 2 px from an out-of-context target fails
`target-offset`; alone it passes).

## Geometry model (inferred from data, consistent across every recorded case)

1. **Free pieces.** Take the target's border box and split it around the boxes painted above
   it (other targets for partial obscuring; any element whose box holds all of it makes it
   `obscured`). The splitting yields the strips left and right of, above and below, each
   cover; the **pruned** pieces drop strips inside larger ones. #08: 40×40 at (10,10) under a
   40×40 target at (30,30) → 20×40. #54: 60×60 with twelve 8×8 targets on top → 60×22.
2. **Size check.** The measured piece is the largest-area pruned piece among those meeting
   `minSize` in both dimensions, or the largest of all when none does (cases 90, 91).
   `target-size` passes when it is ≥ `minSize` in **both** width and height (24×24 passes,
   #01; 23.9×24 fails, #02).
3. **Offset check.** The target measures from the centre c of **every** piece of its unpruned
   splitting (of each line box, for a `display:inline` target; case 93); each neighbour keeps
   its smallest offset over those centres, and the related nodes are the union, in document
   order. For a neighbour n, with c_n the centre of the bounds of n's pruned pieces and its
   edge pieces those pruned pieces (of each line box, when n is inline):
   - circle = 2 × (|c − c_n| − minOffset/2), the diameter of the largest circle around c that
     misses n's 12px circle (#04: centres 22 apart → 20; #14: 15 → 6; #48: 12 → 0);
   - edge = 2 × distance from c to the nearest edge piece (#07: 10px gap → 20; #50: 5);
   - offset_n = min(circle, edge) when n's box or its largest-area piece is under minOffset in
     either dimension, else edge (case 92).
   - `closestOffset` = min over neighbours, **capped at `minOffset`** (a lone target reports 24,
     #03; with minOffset 30 it reports 30, #26). Distances are rounded to one decimal before
     doubling. `target-offset` passes when closestOffset ≥ minOffset (#05 exactly 24 passes).
   - **Covers for the offset check** (black-box, 2026-12-01; cases 103 to 105). The offset
     check splits a target, for its centres c, its edge pieces and c_n alike, around
     everything painted over it, not only targets: an empty or transparent box, the wrapper
     of another target, a focusable descendant, a target nested inside. A descendant that
     cannot take focus does not count, nor does an ancestor. The covers are taken in document
     order (the unpruned splitting depends on it: 12.8, not 11.6, in case 104). The size check
     still splits around targets only. glance asks the hit test at the centre of each overlap
     whether the element is above the target, and leaves out one the hit test does not find
     (off screen): document order would put a block that floats sit over above them.
4. Reported numbers are rounded to one decimal (`width:18.9`, `closestOffset:21.2`, `20.8`);
   integers print without a decimal.

## Checks and data

### target-size

| Result | data | relatedNodes |
|---|---|---|
| pass, large | `{"messageKey":"large","minSize":24}` when the target's border box, each side rounded to one decimal, is at least 10 × `minSize` both ways (240×240 at the default; 239.5×300 is not; 300×300 at `minSize` 30). Decided first, before covers, overflow and neighbours, and in fast mode too. target-offset does the same with `{"messageKey":"large","minOffset":24}` and 10 × `minOffset` (cases 101, 102) | none |
| pass, large enough | `{"minSize":24,"width":W,"height":H}` (W×H of the unobscured rectangle; #09b reports 40×25 even when passing) | the targets on top that reduced it, if any |
| pass, fully obscured | `{"messageKey":"obscured"}` | every element above it whose box holds it (target or not), in document order (#09, #31, #32, case 96) |
| fail, too small | `{"minSize":24,"width":W,"height":H}` with W×H of the **whole border box** (an already-undersized target that is also partly covered still reports its full box, #50: 10×10; its offset centre is nevertheless taken from the unobscured part) | none |
| fail, reduced below minSize by targets on top | `{"messageKey":"partiallyObscured","minSize":24,"width":W,"height":H}` | the obscuring targets (#08, #22, #54) |
| incomplete, reduced by a non-tabbable target | `{"messageKey":"partiallyObscuredNonTabbable","minSize":24,"width":W,"height":H}` | the tabindex -1 target (#52, #55) |
| incomplete, content overflows a target that does not pass outright | `{"minSize":24,"messageKey":"contentOverflow"}` (this key order) | the overflowing descendants, in document order (cases 97 to 100; below) |

Key order: `messageKey` (when present), `minSize`, `width`, `height`.

Content overflow (black-box, 2026-12-01; cases 97 to 100) is decided before every other
outcome except a pass with a large-enough free rectangle: it also replaces `obscured` and
`partiallyObscured`. An element descendant overflows when its border box reaches outside the
target's by any amount, it has an area, is visible on screen (not `visibility:hidden`,
`opacity:0`, clipped to nothing or cut off), is not itself focusable, and shares a 200px cell
of the viewport with the target. A box spans the cells from `floor(start/200)` to
`floor((end-1)/200)` on each axis (a child ending at 200.5 is still in the first cell, one
ending at 201 is not). A descendant under `position:fixed` counts only for a target under it
too, and the other way round. Text, `display:contents` boxes and zero-area boxes never count;
content clipped by the target's own `overflow:hidden` still does.

### target-offset

| Result | data | relatedNodes |
|---|---|---|
| pass | `{"closestOffset":C,"minOffset":24}` | none |
| fail | `{"closestOffset":C,"minOffset":24}` | **all** neighbour targets closer than minOffset (#42 lists up to eight), in document order |
| incomplete, the too-close neighbour is not tabbable | `{"messageKey":"nonTabbableNeighbor","closestOffset":C,"minOffset":24}` | that neighbour (#33, #52, #60) |

## Outcome rules

- `any`: pass if either check passes. A passing node lists only the passing checks (#02 shows
  only target-offset).
- Violation if both fail. Impact `serious` on the node.
- **Incomplete** instead of violation when (a) either check is incomplete
  (`partiallyObscuredNonTabbable`, `nonTabbableNeighbor`, `contentOverflow`), or (b) the target
  itself has `tabindex="-1"` and neither check passes (then both are listed; case 99's `#p6a`) (#51, #33's `#y`, #60's second tab: no messageKey, plain
  fail data, outcome incomplete).
- A fully obscured target passes (`obscured`), and its offset check passes too.

## Page facts needed

DOM, ARIA role, focusability/tabindex, disabled state, inline-in-text context (block ancestor
and sibling text), Boxes (border boxes, fractional px), Paint order to decide which elements
cover which parts of a target, Visibility. No colour or text facts.

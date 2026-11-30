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

A node is a **target** (and is tested) when all hold:

1. It has a widget role (button, link, checkbox, radio, tab, textbox, combobox/select, slider
   etc.: native `button`, `a[href]`, `input` of all tested types, `select`, `summary`,
   `role=link|button|checkbox|tab` elements), **and** it is focusable: natively, or via
   `tabindex` (any value, including `-1`, #17, #44). `role=button` without tabindex (#19), a
   `tabindex=0` div with no role (#18), an `onclick` div (#20), `contenteditable` (#45),
   `iframe` (#46) and `area` (#29) are NA.
2. It is not disabled (#15) and is rendered (`display:none` NA, #16; `visibility:hidden` is not
   itself tested, #16b). `aria-hidden="true"` targets are not tested (#48) but still act as
   neighbours of other targets.
3. It is not an **inline target in a sentence**: a link inside running text (#11), an
   inline-block link in text (#39) and a checkbox inside a `<label>` with text (#58) are NA.
   Links that are the only content of block list items are tested (#40).
4. Fully obscured targets are still applicable: they pass with `messageKey:"obscured"` (below).

Neighbours considered for offsets are other targets (including tabindex -1 and aria-hidden
ones); non-target elements (a plain `div`, a `tabindex=0` div with no role) are ignored as
neighbours (#34, #35) but can obscure a target.

Two observations from `integration-fixtures.md` §6 (black-box, 2026-11-30): the widget role may
come from a custom element's ElementInternals role when the page exposes it (`api-frames.md`), so
a focusable custom element with an internals `button` role is a target and a neighbour, and with
the internals hidden it is neither; and neighbours and obscuring targets are taken from the whole
page, not only the context (a 10x10 in-context target 2 px from an out-of-context target fails
`target-offset`; alone it passes).

## Geometry model (inferred from data, consistent across every recorded case)

1. **Unobscured rectangle.** For each target, take its border box and remove the parts covered
   by elements painted above it (any element for the `obscured` test; other targets for partial
   obscuring). Its usable area is the **largest axis-aligned rectangle** left. #08: 40×40 at
   (10,10) under a 40×40 target at (30,30) → 20×40 (the left strip). #09b: 40×40 with a 10×10
   target on top at (15,15) → 40×25 (the strip below it). #54: 60×60 with twelve 8×8 targets on
   top → 60×22.
2. **Size check.** `target-size` passes when that rectangle is ≥ `minSize` in **both** width and
   height (24×24 passes, #01; 23.9×24 fails, #02).
3. **Offset check.** Let c be the centre of the target's unobscured rectangle. For each
   neighbour target n (its own unobscured rectangle):
   - if n is itself undersized: offset_n = 2 × (|c − c_n| − minOffset/2), i.e. the diameter of
     the largest circle around c that does not intersect n's 12px circle (#04: centres 22 apart
     → 20; #06: 23 → 22; #05: 24 → 24; #14: 15 → 6; #48: 12 → 0; #37: 22.6 → 21.2);
   - if n meets the size requirement: offset_n = 2 × distance from c to n's rectangle (#07:
     10px gap → 20; #51 7px → 14; #50: c of the 10×5 unobscured part is 2.5px from n → 5;
     #09b: 5px → 10).
   - `closestOffset` = min over neighbours, **capped at `minOffset`** (a lone target reports 24,
     #03; with minOffset 30 it reports 30, #26). Diagonal distance is Euclidean (#38: centres
     28.3 apart → 32.6, capped 24, passes).
   - `target-offset` passes when closestOffset ≥ minOffset (#05 exactly 24 passes).
4. Reported numbers are rounded to one decimal (`width:18.9`, `closestOffset:21.2`, `20.8`);
   integers print without a decimal.

## Checks and data

### target-size

| Result | data | relatedNodes |
|---|---|---|
| pass, large enough | `{"minSize":24,"width":W,"height":H}` (W×H of the unobscured rectangle; #09b reports 40×25 even when passing) | the targets on top that reduced it, if any |
| pass, fully obscured | `{"messageKey":"obscured"}` | the covering element (target or not) (#09, #31, #32) |
| fail, too small | `{"minSize":24,"width":W,"height":H}` with W×H of the **whole border box** (an already-undersized target that is also partly covered still reports its full box, #50: 10×10; its offset centre is nevertheless taken from the unobscured part) | none |
| fail, reduced below minSize by targets on top | `{"messageKey":"partiallyObscured","minSize":24,"width":W,"height":H}` | the obscuring targets (#08, #22, #54) |
| incomplete, reduced by a non-tabbable target | `{"messageKey":"partiallyObscuredNonTabbable","minSize":24,"width":W,"height":H}` | the tabindex -1 target (#52, #55) |

Key order: `messageKey` (when present), `minSize`, `width`, `height`.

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
  (`partiallyObscuredNonTabbable`, `nonTabbableNeighbor`), or (b) the target itself has
  `tabindex="-1"` and both checks fail (#51, #33's `#y`, #60's second tab: no messageKey, plain
  fail data, outcome incomplete).
- A fully obscured target passes (`obscured`), and its offset check passes too.

## Page facts needed

DOM, ARIA role, focusability/tabindex, disabled state, inline-in-text context (block ancestor
and sibling text), Boxes (border boxes, fractional px), Paint order to decide which elements
cover which parts of a target, Visibility. No colour or text facts.

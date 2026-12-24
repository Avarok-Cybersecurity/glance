# Rules chapters C: conventions shared by the visual and structure/media files

This file defines the notation used in every `rules-visual-*.md` and `rules-structure-media-*.md`
file written by spec author C. Result-object semantics in general (outcome groups, how a rule's
outcome is derived from its any/all/none checks, `impact` aggregation, `relatedNodes`, the
`error-occurred` pseudo-check) are specified by author A in the `results-*` and `concepts-*` files;
where this chapter states such a fact it is only what was observed for these rules.

## How the black-box cases were recorded

- axe-core 4.14.1 injected into headless Chromium (Playwright 1.65, Chrome Headless Shell 159),
  viewport 1280 x 900, device scale 1, all network requests aborted, `axe.run(document,
  {runOnly: {type: 'rule', values: [<rule>]}})`. Data URIs still load.
- Check options were changed with `axe.configure({checks: [{id, options}]})` before the run.
  Observed: `configure` **replaces** a check's whole options object; omitting a default key (for
  example passing only `{boldValue: 600}` to color-contrast) made the check throw, and the node
  came back `incomplete` with a single `none` check `error-occurred` whose data carries
  `message`, `stack`, `name`, `ruleId` and `method`. Implementers should reproduce the replace
  semantics; the throwing is incidental.
- Frame cases used `srcdoc` iframes with axe injected into every frame and `allowedOrigins:
  ['<unsafe_all_origins>']` configured in each frame; node targets inside frames are arrays such
  as `["iframe","html"]`.
- Every HTML input in these files was written by author C for this purpose.

## Notation in the case tables

- **Outcome**: `V` violation, `P` pass, `I` incomplete (needs review), `NA` inapplicable (the
  rule id is in `inapplicable` because no node matched).
- **Checks**: `any:a,b` lists the check ids reported in that group for the node; `none:x` and
  `all:y` likewise. Data is shown as compact JSON after the id, `a{...}`; a bare string datum is
  shown `a"text"`. `rel=` gives `relatedNodes` targets.
- Unless a table says otherwise the input is the content of `<body>` in this wrapper:
  `<!doctype html><html lang="en"><head><title>t</title><style>body{margin:8px;font:16px/1.4
  Arial;color:#000;background:#fff}</style></head><body>…</body></html>`. Tables that need a
  different wrapper say so in their heading.

## Facts observed about how checks are listed (all rules in these chapters)

1. A **passing** node lists in an `any` group only the checks that passed; failed alternatives
   are omitted. A **violating** node lists every check of a failed `any` group.
2. In a `none` group, a violating node lists the checks that fired; a passing node lists all
   `none` checks (none fired).
3. In an `all` group, a violating node lists only the checks that failed; a passing node lists all.
4. Node `impact` is `null` on passing nodes and the rule impact on violation and incomplete
   nodes. The rule-level `impact` of the *passes* entry is `null` unless the same rule also has
   violating or incomplete nodes in the run, in which case it equals the rule impact.
5. `data` is `null` (absent in the compact notation) for checks that record nothing.

## Page facts vocabulary (used in each rule's "Page facts needed" section)

| Fact | Meaning for a snapshot design |
|---|---|
| DOM | element tree, attributes, text nodes, shadow roots, frame boundaries |
| ARIA | computed role and accessible name (spec B's chapters define these) |
| Styles | computed style values for named properties, including `::before`/`::after` |
| Inline style text | the raw `style` attribute declarations with their `!important` flags |
| Stylesheets | CSSOM rules, including `@media` blocks, with load failures distinguishable |
| Boxes | border-box client rects per element (all fragments for inline elements) |
| Text boxes | client rects of the text runs of an element's own text nodes |
| Paint order | which elements are painted at a point, top to bottom (the result of `elementsFromPoint`), honouring stacking contexts (CSS 2.1 Appendix E) |
| Scroll | scroll container geometry: client size, scroll size, overflow values, current offsets |
| Visibility | whether the element is rendered and perceivable (display, visibility, opacity 0, clip, off-screen, inert, aria-hidden as relevant) |
| Media | `HTMLMediaElement` state: duration, paused, muted, `currentSrc`, `<track>` children |
| Document | `document.title`, `<html>` attributes, `<meta>` elements anywhere in the tree |

## Files in this chapter set

| File | Rules |
|---|---|
| rules-visual-color-contrast-1.md | color-contrast: metadata, applicability, data shape, colour model |
| rules-visual-color-contrast-2.md | color-contrast: shadows, stroke, pseudo content, options, messageKeys |
| rules-visual-color-contrast-3.md | color-contrast: black-box cases |
| rules-visual-color-contrast-4.md | color-contrast: edges, coverage and scrolling |
| rules-visual-link-in-text-block.md | link-in-text-block |
| rules-visual-target-size-1.md, -2.md | target-size |
| rules-visual-layout.md | avoid-inline-spacing, css-orientation-lock, scrollable-region-focusable, meta-viewport |
| rules-structure-media-images.md | area-alt, image-alt, input-image-alt, object-alt, role-img-alt, svg-img-alt, server-side-image-map |
| rules-structure-media-document.md | document-title, html-has-lang, html-lang-valid, html-xml-lang-mismatch, valid-lang, meta-refresh, bypass |
| rules-structure-media-lists-text.md | list, listitem, definition-list, dlitem, p-as-heading, blink, marquee, duplicate-id-aria |
| rules-structure-media-frames-tables.md | frame-focusable-content, frame-title, frame-title-unique, table-fake-caption, td-has-header, td-headers-attr, th-has-data-cells |
| rules-structure-media-media.md | audio-caption, video-caption, no-autoplay-audio |
| SOURCES-C.md | sources consulted |

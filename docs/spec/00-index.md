# Clean-room specification of axe-core 4.14.1: index

Behavioural specification for an independent reimplementation (MIT OR Apache-2.0) of the
accessibility engine axe-core 4.14.1 (MPL-2.0). Written only from public documentation, W3C
standards and black-box runs of the published package; no implementation source was read. Each
author lists its sources in its `SOURCES-*.md`.

Authors: **A** = API, options, results, metadata, concepts; **B** = ARIA, name and form rules;
**C** = visual, structure and media rules.

Reading order for implementers: `api-run.md` → `options-*.md` → `results-*.md` → `concepts-*.md`
→ `rules-metadata.md` → rule chapters (start with each author's `00-conventions` file).

Markers used throughout: **obs** = observed in a black-box run; **DEV** = the engine deviates from
the cited standard and the spec follows the engine; "docs" = stated in the reference
documentation.

## Files

| File | Contents |
|---|---|
| `00-index.md` | This index |
| `SOURCES-A.md` | Sources for spec author A (API, options, results, metadata, concepts) |
| `SOURCES-B.md` | Sources used by spec author B (ARIA, name and form rules) |
| `SOURCES-C.md` | Sources used by spec author C (visual, geometry, document-structure and media rules) |
| `api-configure.md` | API: `axe.configure`, `axe.reset`, `axe.resetLocale` |
| `api-frames.md` | API: frames — `runPartial`/`finishRun`, `frameMessenger`, origins, `externalAPIs` |
| `api-reporters.md` | API: `getRules`, reporters, `version`, `source`, plugins |
| `api-run.md` | API: `axe.run` |
| `api-utils.md` | API: `setup`/`teardown`, public `axe.utils`, documented `axe.commons` |
| `concepts-accessible-name.md` | Concept: accessible name, as the engine computes it |
| `concepts-aria-tables.md` | Concept: the ARIA role and attribute tables the engine enforces |
| `concepts-focus-lang.md` | Concepts: focusability, tab order, language tags |
| `concepts-roles.md` | Concept: roles (implicit mapping, the `role` attribute, presentational conflicts) |
| `concepts-tree.md` | Concepts: the flattened tree, shadow DOM, iframes |
| `concepts-visibility.md` | Concept: hidden and visible |
| `integration-fixtures.md` | Running the reference's own integration fixtures (v4.14.1) against glance in CI |
| `options-context.md` | The context argument |
| `options-run.md` | Run options |
| `results-selectors.md` | Results: `target`, `ancestry` and `xpath` |
| `results-semantics.md` | Results: outcomes, impacts, check lists, ordering, messages |
| `results-shape.md` | Results object: shape |
| `rules-aria-00-conventions.md` | ARIA, name and form rules: conventions (spec B) |
| `rules-aria-attrs-allowed.md` | aria-allowed-attr and aria-conditional-attr |
| `rules-aria-attrs-prohibited-required.md` | aria-prohibited-attr and aria-required-attr |
| `rules-aria-attrs-valid.md` | aria-valid-attr and aria-valid-attr-value |
| `rules-aria-context.md` | aria-required-children and aria-required-parent |
| `rules-aria-hidden.md` | aria-hidden-body and aria-hidden-focus |
| `rules-aria-names.md` | Accessible-name rules for custom ARIA widgets |
| `rules-aria-roles.md` | aria-roles, aria-deprecated-role, aria-roledescription, aria-braille-equivalent |
| `rules-aria-tables-elements.md` | ARIA data tables: HTML elements |
| `rules-aria-tables-roles.md` | ARIA data tables: roles |
| `rules-aria-tables-values.md` | ARIA data tables: value types, context, autocomplete tokens |
| `rules-metadata.md` | Rules metadata (all 105 rules of 4.14.1) |
| `rules-names-forms-buttons-links.md` | button-name, input-button-name, link-name, summary-name |
| `rules-names-forms-fields.md` | label, select-name, form-field-multiple-labels |
| `rules-names-forms-misc.md` | autocomplete-valid, label-content-name-mismatch, nested-interactive |
| `rules-structure-media-document.md` | Document rules: document-title, html-has-lang, html-lang-valid, html-xml-lang-mismatch, valid-lang, meta-refresh, bypass |
| `rules-structure-media-frames-tables.md` | Frames and tables: frame-focusable-content, frame-title, frame-title-unique, table-fake-caption, td-has-header, td-headers-attr, th-has-data-cells |
| `rules-structure-media-images.md` | Image rules: area-alt, image-alt, input-image-alt, object-alt, role-img-alt, svg-img-alt, server-side-image-map |
| `rules-structure-media-lists-text.md` | list, listitem, definition-list, dlitem, p-as-heading, blink, marquee, duplicate-id-aria |
| `rules-structure-media-media.md` | Media rules: audio-caption, video-caption, no-autoplay-audio |
| `rules-visual-00-conventions.md` | Rules chapters C: conventions shared by the visual and structure/media files |
| `rules-visual-color-contrast-1.md` | color-contrast (1 of 4): metadata, applicability, data, colour model |
| `rules-visual-color-contrast-2.md` | color-contrast (2 of 4): shadows, pseudo-elements, options, messageKeys |
| `rules-visual-color-contrast-3.md` | color-contrast (3 of 4): black-box cases |
| `rules-visual-color-contrast-4.md` | color-contrast (4 of 4): edges, coverage and scrolling |
| `rules-visual-layout.md` | avoid-inline-spacing, css-orientation-lock, scrollable-region-focusable, meta-viewport |
| `rules-visual-link-in-text-block.md` | link-in-text-block |
| `rules-visual-target-size-1.md` | target-size (1 of 2): metadata, applicability, checks, geometry |
| `rules-visual-target-size-2.md` | target-size (2 of 2): black-box cases |

## MVP rules (70)

The rules returned by `getRules(['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa'])`, in
registry order. `default` = enabled in a bare `run()` (`no` rules run only when selected by
`runOnly` or `rules`). Impact and default from `rules-metadata.md`; owner chapter from the B/C
files' headings.

| # | rule | impact | default | owner | chapter |
|---|---|---|---|---|---|
| 1 | `area-alt` | critical | yes | C | `rules-structure-media-images.md` |
| 2 | `aria-allowed-attr` | critical | yes | B | `rules-aria-attrs-allowed.md`, `rules-aria-tables-roles.md` |
| 3 | `aria-braille-equivalent` | serious | yes | B | `rules-aria-roles.md` |
| 4 | `aria-command-name` | serious | yes | B | `rules-aria-names.md` |
| 5 | `aria-conditional-attr` | serious | yes | B | `rules-aria-attrs-allowed.md`, `rules-aria-tables-elements.md` |
| 6 | `aria-deprecated-role` | minor | yes | B | `rules-aria-roles.md`, `rules-aria-tables-roles.md` |
| 7 | `aria-hidden-body` | critical | yes | B | `rules-aria-hidden.md` |
| 8 | `aria-hidden-focus` | serious | yes | B | `rules-aria-hidden.md` |
| 9 | `aria-input-field-name` | serious | yes | B | `rules-aria-names.md` |
| 10 | `aria-meter-name` | serious | yes | B | `rules-aria-names.md` |
| 11 | `aria-progressbar-name` | serious | yes | B | `rules-aria-names.md` |
| 12 | `aria-prohibited-attr` | serious | yes | B | `rules-aria-attrs-prohibited-required.md` |
| 13 | `aria-required-attr` | critical | yes | B | `rules-aria-attrs-prohibited-required.md`, `rules-aria-tables-roles.md` |
| 14 | `aria-required-children` | critical | yes | B | `rules-aria-context.md`, `rules-aria-tables-values.md` |
| 15 | `aria-required-parent` | critical | yes | B | `rules-aria-context.md`, `rules-aria-tables-values.md` |
| 16 | `aria-roledescription` | serious | no | B | `rules-aria-roles.md` |
| 17 | `aria-roles` | critical | yes | B | `rules-aria-roles.md`, `rules-aria-tables-roles.md` |
| 18 | `aria-tab-name` | serious | yes | B | `rules-aria-names.md` |
| 19 | `aria-toggle-field-name` | serious | yes | B | `rules-aria-names.md` |
| 20 | `aria-tooltip-name` | serious | yes | B | `rules-aria-names.md` |
| 21 | `aria-valid-attr-value` | critical | yes | B | `rules-aria-attrs-valid.md`, `rules-aria-tables-values.md` |
| 22 | `aria-valid-attr` | critical | yes | B | `rules-aria-attrs-valid.md`, `rules-aria-tables-values.md` |
| 23 | `audio-caption` | critical | no | C | `rules-structure-media-media.md` |
| 24 | `autocomplete-valid` | serious | yes | B | `rules-aria-tables-values.md`, `rules-names-forms-misc.md` |
| 25 | `avoid-inline-spacing` | serious | yes | C | `rules-visual-layout.md` |
| 26 | `blink` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 27 | `button-name` | critical | yes | B | `rules-names-forms-buttons-links.md` |
| 28 | `bypass` | serious | yes | C | `rules-structure-media-document.md` |
| 29 | `color-contrast` | serious | yes | C | `rules-visual-color-contrast-1.md`, `rules-visual-color-contrast-2.md`, `rules-visual-color-contrast-3.md`, `rules-visual-color-contrast-4.md` |
| 30 | `css-orientation-lock` | serious | no | C | `rules-visual-layout.md` |
| 31 | `definition-list` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 32 | `dlitem` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 33 | `document-title` | serious | yes | C | `rules-structure-media-document.md` |
| 34 | `duplicate-id-aria` | critical | yes | C | `rules-structure-media-lists-text.md` |
| 35 | `form-field-multiple-labels` | moderate | yes | B | `rules-names-forms-fields.md` |
| 36 | `frame-focusable-content` | serious | yes | C | `rules-structure-media-frames-tables.md` |
| 37 | `frame-title-unique` | serious | yes | C | `rules-structure-media-frames-tables.md` |
| 38 | `frame-title` | serious | yes | C | `rules-structure-media-frames-tables.md` |
| 39 | `html-has-lang` | serious | yes | C | `rules-structure-media-document.md` |
| 40 | `html-lang-valid` | serious | yes | C | `rules-structure-media-document.md` |
| 41 | `html-xml-lang-mismatch` | moderate | yes | C | `rules-structure-media-document.md` |
| 42 | `image-alt` | critical | yes | C | `rules-structure-media-images.md` |
| 43 | `input-button-name` | critical | yes | B | `rules-names-forms-buttons-links.md` |
| 44 | `input-image-alt` | critical | yes | C | `rules-structure-media-images.md` |
| 45 | `label-content-name-mismatch` | serious | yes | B | `rules-names-forms-misc.md` |
| 46 | `label` | critical | yes | B | `rules-names-forms-buttons-links.md`, `rules-names-forms-fields.md` |
| 47 | `link-in-text-block` | serious | yes | C | `rules-visual-link-in-text-block.md` |
| 48 | `link-name` | serious | yes | B | `rules-names-forms-buttons-links.md` |
| 49 | `list` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 50 | `listitem` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 51 | `marquee` | serious | yes | C | `rules-structure-media-lists-text.md` |
| 52 | `meta-refresh` | critical | yes | C | `rules-structure-media-document.md` |
| 53 | `meta-viewport` | moderate | yes | C | `rules-visual-layout.md` |
| 54 | `nested-interactive` | serious | yes | B | `rules-names-forms-misc.md` |
| 55 | `no-autoplay-audio` | moderate | yes | C | `rules-structure-media-media.md` |
| 56 | `object-alt` | serious | yes | C | `rules-structure-media-images.md` |
| 57 | `p-as-heading` | serious | no | C | `rules-structure-media-lists-text.md` |
| 58 | `role-img-alt` | serious | yes | C | `rules-structure-media-images.md` |
| 59 | `scrollable-region-focusable` | serious | yes | C | `rules-visual-layout.md` |
| 60 | `select-name` | critical | yes | B | `rules-names-forms-fields.md` |
| 61 | `server-side-image-map` | minor | yes | C | `rules-structure-media-images.md` |
| 62 | `summary-name` | serious | yes | B | `rules-names-forms-buttons-links.md` |
| 63 | `svg-img-alt` | serious | yes | C | `rules-structure-media-images.md` |
| 64 | `table-fake-caption` | serious | no | C | `rules-structure-media-frames-tables.md` |
| 65 | `target-size` | serious | no | C | `rules-visual-target-size-1.md`, `rules-visual-target-size-2.md` |
| 66 | `td-has-header` | critical | no | C | `rules-structure-media-frames-tables.md` |
| 67 | `td-headers-attr` | serious | yes | C | `rules-structure-media-frames-tables.md` |
| 68 | `th-has-data-cells` | serious | yes | C | `rules-structure-media-frames-tables.md` |
| 69 | `valid-lang` | serious | yes | C | `rules-structure-media-document.md` |
| 70 | `video-caption` | critical | yes | C | `rules-structure-media-media.md` |

## Rules outside the MVP

The other 35 rules (best practices, experimental, AAA, deprecated without a WCAG A/AA tag, and
`frame-tested`) have metadata in `rules-metadata.md` only; their behaviour is not specified in a
rule chapter yet. `frame-tested`'s result shape is in `results-shape.md`.

## Cross-chapter conventions

- Result shape, outcome/impact aggregation, ordering and selectors: `results-*.md`. Rule chapters
  list only rule-specific checks, `data` and outcomes.
- Accessible names, visibility, roles, focus and language: `concepts-*.md`; B's tables
  (`rules-aria-tables-*.md`) give the full per-role/per-element data used by the ARIA rules and
  take precedence over the summary in `concepts-aria-tables.md` where they are more detailed.
- Every file is at most 250 lines.

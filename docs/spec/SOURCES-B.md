# Sources used by spec author B (ARIA, name and form rules)

Retrieval date for every entry: 2026-11-29. "Fetched" means the document was downloaded and read
in this session; "cited" means the published standard is the normative reference for a table or
deviation note and was consulted from the author's existing knowledge of it, then cross-checked
black box. No implementation source of axe-core (nothing under `lib/` or `locales/`, nothing in
`axe.js`/`axe.min.js` beyond injecting it into a page) was opened.

## axe-core public documentation (MPL-2.0 text; facts only, no prose copied)

| Source | URL | Use |
|---|---|---|
| Rule descriptions, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/rule-descriptions.md | Fetched. Rule ids, impacts, tags, ACT ids, enabled/deprecated status |
| Check options, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/check-options.md | Fetched. Option names and defaults: elementsAllowedAriaLabel, reviewEmpty, ownGroupRoles, supportedRoles, invalidTableRowAttrs, stateTerms, ignoredValues, pixelThreshold, occurrenceThreshold, reviewOnFail. Links in it into `lib/` were not followed |
| CHANGELOG, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CHANGELOG.md | Fetched; grepped for rule/check names (label-content-name-mismatch enabled by default, aria-level review, radio support in aria-conditional-attr, webauthn) |
| Deque University rule pages | https://dequeuniversity.com/rules/axe/4.14/{rule-id} | Cited as the help URL pattern only; not fetched |

## Black box

| Source | Use |
|---|---|
| npm `axe-core@4.14.1` run in Chrome Headless Shell via Playwright 1.65.1, `tools/blackbox/record.mjs` and a batch variant with the same string stripping | Every case and sweep in the chapters. Sweeps: 130 roles x 53 attributes; 95 element forms x 53 attributes; 230 attribute values; ~190 autocomplete values; role validity, required attributes, required children/parent, roledescription |
| `axe.getRules()` in the page | Rule ids, tags and ACT ids only (help strings discarded) |

## W3C standards (cited)

| Source | URL | Use |
|---|---|---|
| WAI-ARIA 1.2 | https://www.w3.org/TR/wai-aria-1.2/ | Role definitions (§5.4), supported/required states, required context and owned elements, children presentational, naming prohibited, attribute value types (§6), deprecations |
| WAI-ARIA 1.3 (Editor's/Working Draft) | https://w3c.github.io/aria/ | aria-braillelabel, aria-brailleroledescription, aria-description, aria-colindextext, aria-rowindextext, aria-actions; roles comment, mark, suggestion, sectionheader, sectionfooter, image |
| DPUB-ARIA 1.1 | https://www.w3.org/TR/dpub-aria-1.1/ | doc-* roles, deprecated doc-biblioentry/doc-endnote, doc-pageheader/doc-pagefooter |
| Graphics ARIA (WAI-ARIA Graphics Module) | https://www.w3.org/TR/graphics-aria-1.0/ | graphics-document/object/symbol |
| Accessible Name and Description Computation 1.2 | https://www.w3.org/TR/accname-1.2/ | Name from content, aria-labelledby with hidden targets, CSS generated content |
| HTML Accessibility API Mappings (HTML-AAM) | https://www.w3.org/TR/html-aam-1.0/ | Implicit roles of HTML elements; label/placeholder/title as name sources |
| ARIA in HTML | https://www.w3.org/TR/html-aria/ | Allowed ARIA attributes per element (br, wbr, picture, col, colgroup), aria-checked on native checkbox/radio |
| HTML Living Standard, autofill | https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#autofill | Autofill detail tokens and grammar, control-type appropriateness |
| WCAG 2.2 | https://www.w3.org/TR/WCAG22/ | Success criteria 1.1.1, 1.3.1, 1.3.5, 2.4.4, 2.5.3, 3.3.2, 4.1.2 |
| Understanding WCAG 2.2 | https://www.w3.org/WAI/WCAG22/Understanding/ | Intent of 1.3.5 and 2.5.3 |

## W3C ACT rules (cited; IDs from rule-descriptions.md)

| ACT id | URL | Rules |
|---|---|---|
| 5c01ea | https://act-rules.github.io/rules/5c01ea | aria-allowed-attr, aria-conditional-attr, aria-prohibited-attr |
| 674b10 | https://act-rules.github.io/rules/674b10 | aria-roles, aria-deprecated-role |
| 6cfa84 | https://act-rules.github.io/rules/6cfa84 | aria-hidden-focus |
| e086e5 | https://act-rules.github.io/rules/e086e5 | aria-input-field-name, aria-toggle-field-name, label, select-name |
| 4e8ab6 | https://act-rules.github.io/rules/4e8ab6 | aria-required-attr |
| bc4a75 | https://act-rules.github.io/rules/bc4a75 | aria-required-children |
| ff89c9 | https://act-rules.github.io/rules/ff89c9 | aria-required-children, aria-required-parent |
| 6a7281 | https://act-rules.github.io/rules/6a7281 | aria-valid-attr-value |
| 5f99a7 | https://act-rules.github.io/rules/5f99a7 | aria-valid-attr |
| 97a4e1 | https://act-rules.github.io/rules/97a4e1 | aria-command-name, button-name, input-button-name |
| m6b1q3 | https://act-rules.github.io/rules/m6b1q3 | button-name |
| c487ae | https://act-rules.github.io/rules/c487ae | link-name |
| 307n5z | https://act-rules.github.io/rules/307n5z | nested-interactive |
| 73f2c2 | https://act-rules.github.io/rules/73f2c2 | autocomplete-valid |
| 2ee8b8 | https://act-rules.github.io/rules/2ee8b8 | label-content-name-mismatch |

ACT pages were not re-fetched this session; deviation notes against them describe their
published applicability and expectations in general terms and should be re-checked against the
pages (and their W3C-licensed test cases) by the implementer's conformance suite.

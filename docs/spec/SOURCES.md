# Sources of the specification

docs/spec/ was written by three spec authors (A, B, C) from public documentation, published
standards and black-box runs of axe-core 4.14.1 (MPL-2.0), on 2026-11-29. None of them opened
the reference's implementation, rule, check or locale source. Their individual source lists:

- [SOURCES-A.md](SOURCES-A.md): API, options, results, concepts, rule metadata.
- [SOURCES-B.md](SOURCES-B.md): ARIA, name and form rules, and the ARIA data tables.
- [SOURCES-C.md](SOURCES-C.md): visual, geometry, structure and media rules.

Black-box inputs were HTML pages written by the spec authors. The recorder,
tools/blackbox/record.mjs, removes every human-readable string from the reference's output
before it is recorded.

## D. Integration fixtures chapter (`integration-fixtures.md`)

Written 2026-11-29 by a fourth spec author from public docs and issue/PR descriptions only. No
file under `test/` (fixtures, expected-results JSON, harness or test source) and no file under
`lib/` was opened. Directory names and entry counts under `test/integration/` came from the
GitHub contents API listing; no listed file was fetched.

| Source (version) | Used for |
|---|---|
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/code-submission-guidelines.md` | rules/full split, HTML+JSON pair, JSON keys, node reference format |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/pull-request-checklist.md` | rules vs full, test scripts |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/developer-guide.md` | test scripts, built bundle requirement, port 9876, full pages via webdriver |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/rule-development.md` | iframe and shadow DOM fixture requirements |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CONTRIBUTING.md` | `test:integration` and per-suite scripts |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CHANGELOG.md` | history of integration HTML/JSON files |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/README.md` | background |
| `https://api.github.com/repos/dequelabs/axe-core/contents/test/integration?ref=v4.14.1` (and `/rules`, `/full`) | subdirectory names, entry counts |
| `https://api.github.com/repos/dequelabs/axe-core/git/refs/tags/v4.14.1` | tag commit hash |
| `https://codeload.github.com/dequelabs/axe-core/tar.gz/refs/tags/v4.14.1` | tarball URL (HEAD only) |
| `https://github.com/dequelabs/axe-core/pull/5121` (description, merged before v4.14.1) | Web Test Runner, preprocessing, root-document runs |
| `https://github.com/dequelabs/axe-core/pull/1738` (description) | deprecated rules skipped |
| `https://github.com/dequelabs/axe-core/pull/5414` (description, unmerged at retrieval) | `incomplete` group in rule fixtures |
| `https://github.com/dequelabs/axe-core/pull/5415` (description, unmerged at retrieval) | helper `frames` pages, iframe paths |
| `https://github.com/dequelabs/axe-core/pull/5540` (description) | "inapplicable integration fixture" wording |
| `https://github.com/dequelabs/axe-core/issues/3561`, `/issues/4570` (descriptions) | full-page URLs on port 9876, nightly runs |
| `https://github.com/dequelabs/axe-core/issues/5450` (description) | context only; a user's `runOnly` usage, not the harness |

## E. Corrections: meta-refresh upper bound, single-digit label content (2026-11-29)

A fifth spec author re-probed two behaviours with tools/blackbox/record.mjs and two throwaway
drivers of the same shape (one calling `axe.configure` with check options first), all running
the installed axe-core 4.14.1 in Playwright Chromium (playwright 1.65.1) with only the one rule
enabled. Inputs were pages it wrote itself; no implementation, rule, check or test file was read.

| Source (version) | Used for |
|---|---|
| Black-box runs, axe-core 4.14.1, rule `meta-refresh` | delays 0 to 100000 with and without a URL; configured `minDelay`/`maxDelay` |
| Black-box runs, axe-core 4.14.1, rule `label-content-name-mismatch` | single ASCII digits, non-ASCII digits, `²`, `½`, single letters |
| `https://dequeuniversity.com/rules/axe/4.14/meta-refresh` (retrieved 2026-11-29) | 20-hour threshold wording, impact, standards |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CHANGELOG.md` | 4.5.0 "Add WCAG's 20-hour exception" (#3525), `meta-refresh-no-exceptions` (#3530); label-content-name-mismatch entries (#5345, #5419, #5437, #4402, #1822) |
| WCAG 2.2, Success Criterion 2.2.1 Timing Adjustable | the 20-hour exception |

## F. Gap G1: fixture page setup, ElementInternals, page-level rules (2026-11-30)

A spec author answered G1 (`integration-fixtures.md` §6) from public docs, PR and issue
descriptions (prose only, no diffs) and black-box runs of the installed axe-core 4.14.1 in
Playwright Chromium, on pages it wrote. No implementation, rule, check, locale or test file, and
no integration fixture, was opened; fixture outcomes came from this repository's CI log, which
prints only fixture names, groups and selectors.

| Source (version) | Used for |
|---|---|
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/element-internals.md` | discovery protocol, "role only" note |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/external-apis.md` | `externalAPIs` internals data, timeout |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/context.md` | (c) context forms; silent on fixture containers |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/API.md` | (b) run and configure options |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/check-options.md` | `target-size.minSize`, `target-offset.minOffset` |
| `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CHANGELOG.md` | 4.12.0 #5080, #5099, #5105, #5119; 4.13.0 #5163-#5172, #5182, #5284 |
| `node_modules/axe-core/axe.d.ts` (4.14.1) | `externalAPIs({ getElementInternals, elementInternalsTimeout })` |
| `https://github.com/dequelabs/axe-core/issues/5039`, `/pull/5080`, `/pull/5099`, `/pull/5119`, `/pull/5163`, `/pull/5168`, `/pull/5172`, `/issues/5277`, `/pull/5284` (descriptions, retrieved 2026-11-30) | which rules use internals, partial support, internals on by default, test helpers exist |
| Black-box: differential cases `list/33-internals-children`, `listitem/17-internals-parent`, `aria-required-parent/34-internals-parent`, `aria-required-children/53-internals-child`, `aria-allowed-attr/41-internals-role`, `aria-allowed-attr/42-custom-element-no-role`, `aria-required-attr/55-internals-props`, `aria-valid-attr-value/42-internals-expanded` | per-rule internals effects; role-less custom elements |
| Black-box: pages described inline in `integration-fixtures.md` §6 (heading-order, target-size; rules glance has not built) | page-wide reading beyond the context; frames; internals `ariaLevel` and widget roles |
| Black-box: `axe.externalAPIs` with `getElementInternals` vs `elementInternals` keys, role and `ariaExpanded`/`ariaChecked` data on undefined elements | `api-frames.md` correction |
| This repository's CI log, job "Reference integration fixtures (Chromium)", run 46431568513 | the ten fixtures' mismatching selectors; no 404 for scripts; no page errors |

# Sources of the specification

docs/spec/ was written by three spec agents (A, B, C) from public documentation, published
standards and black-box runs of axe-core 4.14.1 (MPL-2.0), on 2026-11-29. None of them opened
the reference's implementation, rule, check or locale source. Their individual source lists:

- [SOURCES-A.md](SOURCES-A.md): API, options, results, concepts, rule metadata.
- [SOURCES-B.md](SOURCES-B.md): ARIA, name and form rules, and the ARIA data tables.
- [SOURCES-C.md](SOURCES-C.md): visual, geometry, structure and media rules.

Black-box inputs were HTML pages written by the spec agents. The recorder,
tools/blackbox/record.mjs, removes every human-readable string from the reference's output
before it is recorded.

## D. Integration fixtures chapter (`integration-fixtures.md`)

Written 2026-11-29 by a fourth spec agent from public docs and issue/PR descriptions only. No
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

A fifth spec agent re-probed two behaviours with tools/blackbox/record.mjs and two throwaway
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

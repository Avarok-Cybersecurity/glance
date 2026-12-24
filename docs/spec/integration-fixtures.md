# Running the reference's integration fixtures against glance

Purpose: give a clean-side implementer enough to build a CI job that fetches axe-core's own
integration fixtures at tag `v4.14.1` at job time, runs them against glance, and reports only
pass/fail and assertion messages. Written from the reference's public contributor docs and
issue/PR descriptions (see `SOURCES.md`, section D). No fixture file, expected-results file or
test source was opened; where the docs are silent this chapter says **unsettled**.

Clean-room reminders for whoever builds the runner (from the project's clean-room protocol):

- The fetched tree is never committed, vendored, cached into the repo, or uploaded as an
  artifact. It lives only in the job's scratch directory and is deleted at job end.
- Implementers do not read the fetched files. The runner prints, per fixture: the fixture's
  name, the result group, the selector that was expected or unexpected, and pass/fail. That
  output, and nothing else, is what clean-side contributors may look at.
- The runner itself is our code, written from this chapter. It must not be adapted from the
  reference's test harness, preprocessing step or webdriver script.

## 1. Where the fixtures live (v4.14.1)

All integration material sits under `test/integration/` at the repository root. At v4.14.1 that
directory holds four subdirectories and two loose helper files (an adapter and a reporter used
by the reference's own harness; our runner does not use them).

| Subdirectory | What the docs say it holds | Relevant to glance |
|---|---|---|
| `rules/` | Per-rule fixtures that can be exercised inside a single page: an HTML snippet plus a companion JSON file describing the expected outcome | **yes, primary target** |
| `full/` | Tests that need a complete page of their own (or several pages); each is a self-contained browser test with at least one HTML page and a script holding the assertions | yes, secondary |
| `api/` | Tests of the public API run in a browser | optional |
| `virtual-rules/` | Tests of rules run against virtual nodes rather than a DOM | no (script-only; see §5) |

Per-rule organisation (docs): each rule has its own folder under `rules/`, named after the rule
id, containing an HTML file and a JSON file that share the rule's name as their base name. The
contributor guide's worked example uses the `aria-roles` rule: a folder `aria-roles`, holding
`aria-roles.html` and `aria-roles.json`. One rule may need extra pages; a public PR description
mentions helper pages in a `frames` subfolder that a fixture's iframes load. Whether every rule
folder holds exactly one HTML/JSON pair, or some hold several, is **unsettled**: the runner must
discover pairs by globbing rather than assuming one per folder (pair every `X.json` with the
`X.html` beside it).

Size, for sanity checks only: at v4.14.1 `rules/` has 86 entries and `full/` has 56 entries
(a mix of folders and files), counted from the GitHub contents API without opening any of them.

`full/` organisation: one folder per scenario (the docs and issues name scenarios such as a
preload test and an isolated-environment test), each holding an HTML page that is opened
directly in a browser. The docs describe these as complete browser test files, written for a
JavaScript test framework (the contributor guide says Jasmine; the developer guide and the
Web Test Runner migration PR say the suite runs under Mocha). Which framework the v4.14.1 `full`
pages actually use is **unsettled**; the runner should treat each page as opaque and read its
outcome from the page (see §3).

## 2. Fixture format (`rules/`)

The HTML file is a fragment, not a full document: snippets of markup in which each element the
rule is expected to judge carries a unique `id`. The JSON file is a single object. Settled keys:

| Key | Type | Meaning |
|---|---|---|
| `description` | string | Human label for the fixture (the example's value is the rule id followed by "tests") |
| `rule` | string | The rule id under test |
| `violations` | array of node references | Nodes expected in the rule's `violations` group |
| `passes` | array of node references | Nodes expected in the rule's `passes` group |
| `incomplete` | array of node references | Nodes expected in `incomplete` (needs review) |

`violations` and `passes` are named in the contributor guide. `incomplete` is not named there
but a public PR description (#5414, unmerged at retrieval) places expected nodes under an
`incomplete` key in a `rules/` fixture, so treat it as an accepted key. Whether an `inapplicable` key exists is
**unsettled**; a recent PR mentions an "inapplicable integration fixture", which may mean a
fixture whose groups are all empty rather than a separate key. Whether any key is mandatory, and
whether unknown extra keys occur, is **unsettled**: the runner should treat every group key as
optional (absent = not asserted) and log, without failing, any key it does not recognise.

Node references. Each entry of a group is itself an array of strings, matching the reference's
`target` format (see `results-selectors.md`):

- One string: a CSS selector in the top-level fixture document (in practice `#some-id`).
- Several strings: a path through iframes. Every string but the last selects an iframe in the
  document reached so far; the last string selects the node inside the innermost frame. Example
  shape (ours): `["#outer-frame", "#inner-frame", "#node"]`.

Comparison semantics. The docs say only that a contributor adds the new element's id to the
group it should land in. Whether the reference checks that each group is **exactly** the listed
set (order-insensitive), **exactly in order**, or merely **contains** the listed nodes is
**unsettled**. Recommended runner behaviour, so CI is useful either way:

1. For each group present in the JSON, compute glance's `target` arrays for that rule's group.
2. Report every expected reference missing from glance's group (hard failure).
3. Report every reference glance put in that group that the JSON does not list (hard failure in
   "strict" mode, warning in "lenient" mode; start strict, since the example implies the lists
   are kept complete).
4. Compare order-insensitively. Report order mismatches as a separate, non-failing note.
5. Match references by string equality after trimming; if glance's selector generator produces a
   different but equivalent selector for an id'd element, that is a glance bug against
   `results-selectors.md`, and is reported as such rather than normalised away.

## 3. How the reference's tooling runs them (as far as docs say)

Settled:

- The suite runs in headless Chrome. The rule fixtures and the API and virtual-rule suites are
  run by Web Test Runner (scripts `test:unit:integration`, `test:unit:api`,
  `test:unit:virtual-rules`; `test:integration` runs the integration set). Since the
  migration from Karma, the rule fixtures go through a separate preprocessing step that turns
  each HTML/JSON pair into a test before the runner starts.
- Each test runs in the root document, not inside a harness-created iframe (the migration PR
  says the default driver's wrapping iframe broke the tests and was worked around). Our runner
  must therefore load each fixture into a top-level page.
- Tests require a freshly built `axe.js` at the repository root; tests use the built bundle,
  not the sources. For glance this is the substitution point: the runner serves glance's
  axe-compatible browser bundle wherever the fixture pages expect the reference bundle.
- `full/` pages are served by a static HTTP server on port 9876 (`pnpm start`) and opened by
  URL, for example `http://localhost:9876/test/integration/full/<scenario>/<scenario>.html`;
  a webdriver script drives headless Chrome through them in CI.
- Rule guidance: rules that use an `after` step (page-wide counting or hierarchy, such as
  landmarks or heading order) must have iframe cases in their fixtures, and rules that walk
  the tree must have shadow DOM cases. Expect iframe paths and shadow hosts in many fixtures.
- A disabled (deprecated) check makes the rules using it fail their fixtures; deprecated rules
  are skipped by the reference's harness (PR #1738). Glance's runner should skip any fixture
  whose `rule` is not in glance's registry and report it as "skipped: rule not implemented",
  so missing rules never read as passes.

**Unsettled** (none of these is stated in public docs; the runner should choose explicitly and
log its choice):

- Run options. The JSON names one rule, which suggests a single-rule run, but whether the
  reference uses `runOnly` with that rule, enables it if it is disabled by default, or runs all
  rules and filters, is not documented. Recommended: `runOnly` with the one rule id (rule
  type), which also enables rules that are off by default (`options-run.md`).
- The context. Whether the run is scoped to a fixture container element or to the whole
  document is not documented. Recommended: inject the fragment into a container in the body of
  a blank top-level page, then run on the whole `document`, so that page-level rules and
  iframe paths behave as they would on a real page.
- Other options such as `iframes`, `elementRef`, `resultTypes` or `reporter`. Recommended: the
  defaults; in particular leave `resultTypes` unset so all four groups carry full node lists.
- Frame pages: how helper pages for iframes are served (same origin vs cross origin). Serve
  the whole fetched `test/` tree from one static server so relative iframe `src` values resolve.
- How a `full/` page reports success. Recommended: wait for the page's test framework to
  finish, then read its failure count from the page; record per page "passed / N failures"
  plus each failure's title and message. Do not parse the page's script.

## 4. Fetching at job time without committing

- Repository: `https://github.com/dequelabs/axe-core`
- Tag: `v4.14.1` (tag object points at commit `c3f48c6357ceafa6677492091adbf89a72cad527`;
  the runner should verify the checked-out commit equals this and fail otherwise).
- Tarball: `https://codeload.github.com/dequelabs/axe-core/tar.gz/refs/tags/v4.14.1`
  (verified to return gzip). Extract only the `axe-core-4.14.1/test/integration/` subtree
  (plus `test/` siblings that fixture pages reference, if a page 404s on a helper; log every
  404 rather than guessing).
- Sparse alternative: a blobless, depth-1 clone of the tag with sparse checkout limited to
  `test/integration/rules` and `test/integration/full` (cone mode), into the job's temp dir.
- Place the fetch outside the repository working tree (for example under `$RUNNER_TEMP`), add a
  guard that fails the job if any path under the repo matches the fetched tree, and never pass
  that directory to any artifact-upload step. The fetched tree is MPL-2.0 and must not be
  redistributed by us.

## 5. Scope notes

- `virtual-rules/` and `api/` are test scripts, not data fixtures; running them would require
  executing the reference's test source against glance through its own harness. They are out of
  scope for the first runner. If added later, run them unmodified and report only pass/fail and
  assertion messages.
- The docs path in one place says `tests/integration`; the repository path is `test/integration`.
- Related reference suites (ACT mapping, APG) exist under `test/` but are separate from the
  integration fixtures and not covered here.

## 6. Running fixtures: page setup and options (gap G1)

Answers to G1 (`docs/design/04-proof.md` §4.3), from public docs, PR prose and black-box runs of
axe-core 4.14.1 in pages we wrote (Playwright Chromium; sources in `SOURCES.md` §F). Probe pages
for implemented rules are differential cases; their paths are given as "case".

**(a) ElementInternals.** The reference reads ARIA semantics from custom elements' internals by
default since 4.13.0 (changelog #5284; before that it was opt-in). It cannot reach internals
through the platform, so a page must expose them: a global `WeakMap` `globalThis._elementInternals`
keyed by element, or a property `_internals`, `internals` or `internals_`, or a symbol described
`internals` or `privateInternals` (`doc/element-internals.md`); a symbol from `Symbol.for` works
too (obs). Internals held only in a private field are invisible (obs). Alternatively a harness
can hand the data in with `axe.externalAPIs({ getElementInternals })` (`api-frames.md`); then the
engine trusts that data alone, and it applies even to elements that were never defined (obs).
The element-internals doc still says only `role` is used; 4.13.0 added ARIA properties (changelog
#5163-#5172), and the black-box runs confirm both. Observed per rule, with internals exposed by a
discoverable property, versus the same markup with a private field:

| Rule | Effect of exposed internals (obs) | Case |
|---|---|---|
| `list` | a child whose internals role is `listitem` counts as a list item | `list/33-internals-children` |
| `listitem` | a parent whose internals role is `list` satisfies the item | `listitem/17-internals-parent` |
| `aria-required-parent` | a `[role]` child passes inside an internals-role parent; a child whose role is only internal is not judged | `aria-required-parent/34-internals-parent` |
| `aria-required-children` | an internals-role child is an allowed owned child; a parent whose role is only internal is not judged | `aria-required-children/53-internals-child` |
| `aria-required-attr` | a required state set on internals (`ariaChecked`) satisfies a `[role]` element; an element whose role is only internal is not judged | `aria-required-attr/55-internals-props` |
| `aria-allowed-attr` | the internals role decides which attributes are allowed | `aria-allowed-attr/41-internals-role` |
| `aria-valid-attr-value` | internals `ariaExpanded="false"` lets `aria-controls` name a missing id | `aria-valid-attr-value/42-internals-expanded` |
| `heading-order` | internals `ariaLevel` sets a `role=heading` element's level | page below |
| `target-size` | an internals widget role makes a custom element a target and a neighbour | page below |

Related, without internals: a custom element (valid custom-element name, defined or not) with no
role and a non-global ARIA attribute is `incomplete` for `aria-allowed-attr`, where a `div` is a
violation (case `aria-allowed-attr/42-custom-element-no-role`).

**(b) Options that make results depend on more than the page.** From `doc/API.md`,
`doc/check-options.md`, `doc/external-apis.md` and `options-run.md`: `axe.configure` (rule and
check options such as `target-size.minSize`, `target-offset.minOffset`, standards objects, rule
enabling), run options `runOnly`/`rules`, `iframes`, `frameWaitTime`, `preload`, and
`axe.externalAPIs` (internals). `selectors`, `ancestry`, `xpath`, `absolutePaths` and
`elementRef` change only the shape of each node, never which nodes are in which group (obs,
`options-run.md`). Of these, only `externalAPIs` and `configure` can turn the ten fixtures'
expected outcomes on or off; nothing public says which, if any, the reference's harness calls.

**(c) Context.** `doc/context.md` describes includes, excludes, frames and shadow DOM, and says
nothing about fixture containers. The context counts as the whole page only when it is the
document (`options-context.md`); `html`, `head` and `body` are judged only when in context.

**(d) Page-level rules.** Both read the page beyond the context (obs, pages below):
`heading-order` judges an in-context heading against headings outside it (an `h1` before a
container holding an `h3` makes the `h3` a violation; without the `h1` it passes), and orders
headings in frames by their frame's position (an `h4` in a frame between an `h1` and an `h2`
fails). `target-size` counts an out-of-context target as a neighbour or overlap (a 10x10 target
fails beside an out-of-context target 2 px away and passes alone). So content the harness page
holds outside the fixture could change these two rules; our wrapper holds none.

Pages for (d) and the last two rows of (a) (rules glance has not built, so not cases):
`<h1>` outside `<div id=fixture><h3><h4></div>`, run on `#fixture`; `<h1>`, `<iframe>` whose
document holds `<h4>`, `<h2>`; `<x-h role=heading>` whose internals set `ariaLevel` 4 after an
`<h1>` (violation; level 2 without internals); absolutely placed 10x10 buttons beside a custom
element whose internals role is `button`, exposed (violation) or private (pass).

Conclusion. All ten fixtures stay unexplained by anything public, so they are recorded as
depending on the reference's own harness (`docs/COMPAT-FIXTURES.md`). Three of them expect ids
containing `internal`, and every one of the ten moves in the direction the rows above move when internals
are not exposed (an expected pass or incomplete node lands in another group; an expected violation
is not reported). That fits a harness that defines the elements or supplies their internals before
the run, but it is not shown. Ruled out under our runner: no fixture page raised an error or
requested a missing script (CI 404 log), and the probes listed in §4.3.
PR prose says the reference's tests gained shared helpers for element internals (#5080, #5099);
what they do is not public, and glance's runner must not imitate an unpublished harness.

## Diagnostics

For each fixture glance fails, the runner prints one `glance diag` line per mismatched target
(conformance/fixtures/diagnose.mjs): glance's group for the node and, per `any`/`all`/`none`
check, its id, its outcome (pass, fail, cantTell) and a `messageKey` when it is a bare
identifier, or that glance did not report the node. The printer is a whitelist: it never emits
node markup, `failureSummary`, messages, related nodes or any other data value, and it is never
given the reference's results (unit test with negative controls: diagnose.test.mjs).

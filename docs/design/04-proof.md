# 4. Proof plan

The claim is "drop-in": for the rules glance implements, the same page gives the same
results object as the reference, apart from message wording. The claim rests on the
following evidence, in order of authority.

## 4.1 W3C ACT rules test cases (primary conformance suite)

The ACT Rules Community Group publishes test cases (passed, failed, inapplicable) for
the rules that map to WCAG. CI fetches them at a pinned commit of act-rules.github.io at
job time and runs every case that maps to an implemented rule. The test cases are not
committed to this repository. The mapping from ACT rule to glance rule id is our own
table (`conformance/act-map.json`).

- Pass criterion: glance's outcome for each case equals the reference's outcome on the
  same case. Where the reference itself disagrees with the ACT expectation, that case is
  listed in COMPAT-ACT.md with the reference's behaviour, which glance follows.

## 4.2 Differential test against the reference

`conformance/differential/` runs the reference (axe-core 4.14.1, installed as a
devDependency at an exact version) and glance on the same pages in the same browser,
and compares the results objects field by field. The only fields excluded are the
human-readable ones (`description`, `help`, `message`, `failureSummary`) and
`timestamp`.

Corpus: the spec's black-box cases (docs/spec/), the ACT cases, the three phase 0 pages
from HAR, and generated pages (property tests below). A rule is "implemented" in
COMPAT.md only when its differential pass rate is 100% on the corpus.

## 4.3 The reference's own integration fixtures

The reference's repository has per-rule integration fixtures (HTML plus expected
results). They are MPL-licensed: CI fetches them at the pinned tag v4.14.1 at job time
and runs them against glance through our own runner. They are never committed, and
glance's implementers read only the pass/fail lines and assertion messages, never the
fixture source (clean-room protocol, REFRESH.md).

## 4.4 Rust tests on the pure core

- Unit tests per fact, per check and per rule over hand-built snapshots (no browser).
- Property tests (proptest): colour parsing and compositing round-trips; the contrast
  ratio is symmetric and bounded by [1, 21]; the accessible name is stable under
  attribute reordering; hiddenness is monotone down the tree.
- Fuzzing (cargo-fuzz): the snapshot decoder and the CSS colour parser, the two places
  that parse input.
- No concurrency handshakes exist (the core is single-threaded), so loom has nothing to
  model. That is recorded here so its absence is a decision.

## 4.5 Negative controls

Every new check is shown to fail: one rule broken on purpose (a role table entry
removed, a contrast threshold changed), the differential and ACT jobs seen to go red,
then restored. The record lives in REFRESH.md.

## 4.6 Benchmarks

[Chapter 7](07-bench.md).

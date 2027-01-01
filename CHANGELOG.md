# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Try now** (`try/`, the home page's "Try now" section): enter a URL and get a score. The
  page is rendered in a cloud browser (Cloudflare Browser Run), then checked by glance in your
  browser on a sandboxed snapshot. An optional crawl covers up to 100 same-site pages and
  honours robots.txt. Results come in a sortable table with thumbnails; rows appear as pages
  are queued and fill in place, with a progress bar. The Worker refuses private and internal
  addresses at every hop, and a monthly budget caps browser time: once it is used, the
  Worker refuses new sessions and the page says when the free limit resets
  (`docs/design/11-try-now.md`). When a run ends, the results scroll into view and take focus.
- **Live comparison of any page**: the comparison dialog takes an address, filled in with the
  current page's; other sites are rendered through Try now's Worker and compared on that copy
  (`docs/design/09-live-demo.md`).

### Fixed

- The seven ARIA widget name rules (`aria-command-name` and the rest) no longer select an SVG
  `svg` element, whatever its role, and `has-visible-text` fails on a MathML `math` root, as
  axe-core 4.14.1 does. `aria-command-name` now agrees with it on every differential case
  (#50).

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of axe-core. CI checks the pins.

## [0.1.2] - 2026-12-22

The engine and the shipped script are unchanged from 0.1.0. This is the first release published
by the release workflow, with npm provenance, and carries 0.1.1's documentation changes.

### Changed

- Release workflow: instead of re-running the differential suite one step after another, which
  outgrew the job's time limit, it requires CI's own run on the tagged commit to have passed
  (the same suites, run in parallel jobs) before it builds, tests and publishes.

## [0.1.1] - 2026-12-22

Tagged on GitHub but not published to npm: the release job reached its time limit while
re-running the differential suite. Its changes ship in 0.1.2.

### Changed

- README: the status line says the package is on npm, the quick start installs it from npm, and
  the rule counts (71) are generated from `rules.json` by `scripts/gen-rules.mjs`, which CI
  checks; in 0.1.0 they were an unfilled placeholder and rendered empty.
- docs/COMPAT.md: the rules section states what is implemented (the 70 WCAG A/AA rules and
  `frame-tested`) instead of calling them planned, and notes that the W3C ACT cases run in CI.
- llms.txt and CITATION.cff: version and npm availability.
- Development dependencies: Playwright 1.65.2, vitest 5.1.2, @types/node 22.20.7.

## [0.1.0] - 2026-12-02

First release.

### Added

- **Specification** (`docs/spec/`): a clean-room specification of the axe-core 4.14.1 public
  interface (API, options, context, results, selectors, reporters, frames) and of the rules
  glance implements, written from public documentation, W3C standards and black-box runs,
  committed before any implementation.
- **Core** (`crates/glance-a11y`): a `no_std` + `alloc` Rust engine over a snapshot of the
  page, with the browser behind one `Host` trait: snapshot arena, rule registry generated from
  `rules.json`, shared facts (roles, accessible names, focus, visibility, language, labels,
  ownership), ARIA role, attribute and value tables, CSS colour parsing and WCAG contrast
  maths, and primary-language validation from the IANA Language Subtag Registry.
- **wasm build** (`crates/glance-wasm`, `scripts/build-wasm.sh`): the core for
  `wasm32-unknown-unknown`.
- **JavaScript API** (`js/src`): the collector that reads the page in one walk, and the
  `window.axe` interface: `run`, `configure` (including custom rules and checks with
  JavaScript `evaluate`, and `locale`), `reset`, `getRules`, `setup`/`teardown`,
  `runPartial`/`finishRun`, `frameMessenger`, reporters, plugins, `externalAPIs`, and the
  documented `axe.utils` and `axe.commons` members. Frames are tested same- and cross-origin.
- **Builds** (`scripts/build-js.mjs`): `dist/glance.js` and `dist/glance.min.js`, one
  injectable script each with the wasm embedded; `dist/index.cjs`, whose `source` export is
  that script.
- **Selectors**: `target`, `ancestry` and `xpath` in results match the reference's.
- **Rules**: the ARIA, name and form rules marked **same** in `docs/COMPAT.md`.
- **ElementInternals**: the collector reads the role and ARIA properties a page exposes on its
  custom elements' internals, or that `axe.externalAPIs` supplies; the core uses them as the
  implicit role and in place of absent ARIA attributes (`docs/COMPAT.md`).
- **Differential suite** (`conformance/differential/`): every case runs under the reference
  and under glance, three ways (`runOnly`, bare `run()`, `runPartial`/`finishRun`), and the
  results objects are compared field by field.
- **Phase 0 profile** (`bench/phase0/`): a black-box profile of where the reference spends
  its time on recorded pages.
- **CI** (`.github/workflows/ci.yml`): rustfmt, clippy, Rust tests, the wasm build,
  TypeScript, vitest, generated-file freshness, a 250-line file guard and the differential
  suite.
- **All 71 rules** of the WCAG A/AA set plus `frame-tested`, including the layout rules
  (`target-size`, `link-in-text-block` and four more), with per-rule agreement derived from
  the differential suite, the W3C ACT cases and recorded real pages (`docs/COMPAT.md`).
- **Fast mode** (`axe.run(context, { fast: true })`): a glance option that may miss findings
  or report them as incomplete, and never reports a violation exact mode would not; its trades
  are listed in `docs/COMPAT-FAST.md` and a CI job checks the subset invariant.
- **Benchmarks** (`bench/`): whole-run timings on five recorded pages against axe-core
  4.14.1, raw JSONL in `bench/results/`, and the README tables and charts generated from it
  (CI re-generates and compares).
- **Website** (glance.avarok.net) with a live, click-to-load comparison, and a release
  workflow that publishes to npm with trusted publishing.
- Repository files: README, licences, NOTICE, changelog, citation metadata, contributing
  guide, code of conduct, security policy, `llms.txt`, Dependabot, and issue and pull
  request templates.

[Unreleased]: https://github.com/Avarok-Cybersecurity/glance/compare/v0.1.2...main
[0.1.2]: https://github.com/Avarok-Cybersecurity/glance/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Avarok-Cybersecurity/glance/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Avarok-Cybersecurity/glance/releases/tag/v0.1.0

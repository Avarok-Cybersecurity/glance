# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Nothing has been released yet. Everything below is on the default branch and will form the
first release, 0.1.0.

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
- **Try now** (`try/`, the home page's "Try now" section): enter a URL and get a score. The
  page is rendered in a cloud browser (Cloudflare Browser Run), then checked by glance in your
  browser on a sandboxed snapshot. An optional crawl covers up to 100 same-site pages and
  honours robots.txt. Results come in a sortable table with thumbnails. The Worker refuses
  private and internal addresses at every hop, and a monthly budget caps browser time
  (`docs/design/11-try-now.md`).
- Repository files: README, licences, NOTICE, changelog, citation metadata, contributing
  guide, code of conduct, security policy, `llms.txt`, Dependabot, and issue and pull
  request templates.

[Unreleased]: https://github.com/Avarok-Cybersecurity/glance/commits/main

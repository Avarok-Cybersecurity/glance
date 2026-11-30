# Contributing to glance

Thanks for considering it. glance has one promise to keep: code written for axe-core 4.14.1
gets the same results from glance. Most of the rules below protect that promise, and CI
enforces most of them.

## The clean-room rule

axe-core is licensed MPL-2.0; glance is MIT OR Apache-2.0 and is written clean-room. So:

- **Do not open, copy, paraphrase or translate axe-core's source**: its implementation,
  rule, check and locale files, its tests and fixtures, its source maps, and the contents of
  an installed `axe-core` package beyond its public API. This applies to the upstream
  repository, forks and mirrors, and to anything derived from them.
- **Work from the specification** in [`docs/spec/`](docs/spec/00-index.md), the standards it
  cites (WAI-ARIA, HTML-AAM, accname, WCAG, HTML, CSS), the W3C ACT rules, and the
  reference's observable behaviour: run it as a black box in a page and compare outputs,
  as `conformance/differential/` does.
- **If the specification is silent or wrong**, open an issue describing the observed
  behaviour (input page, run options, result) and fix the spec first, citing the source in
  `docs/spec/SOURCES.md`. The implementation follows in a separate change.
- **If you have read axe-core's source**, you can still help with docs, tests built from
  black-box observation, benchmarks and CI, but please do not write rule or engine code.
  Say so in your pull request; it is not held against you.

A pull request that contains or appears to derive from axe-core source will be closed and
the affected code rewritten from the specification.

## Building and testing

You need Node.js 22 and the Rust toolchain pinned in `rust-toolchain.toml` (with `clippy`,
`rustfmt` and the `wasm32-unknown-unknown` target; rustup installs it on first use).

```sh
npm ci
sh scripts/build-wasm.sh          # the core, for wasm32-unknown-unknown
node scripts/build-js.mjs         # dist/glance.js, dist/glance.min.js, dist/index.cjs
npm run typecheck
npx playwright install chromium
npm test                          # vitest
npm run differential              # every case under the reference and under glance

cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -p glance-wasm -- -D warnings
cargo test

npm run gen:check                 # generated files are fresh
npm run check:lines               # 250-line guard
```

CI runs the same commands. Run them before opening a pull request.

## House rules

- **The differential suite is the judge.** A rule is marked **same** in `docs/COMPAT.md` only
  when it agrees with the reference on every differential case. If glance and the reference
  disagree, glance changes, not the case.
- **Every behaviour difference is documented** in `docs/COMPAT.md`, in the same pull request
  that introduces it.
- **Unimplemented means absent.** A rule glance does not implement is not listed by
  `getRules()` and never reported as passing.
- **`rules.json` is the single source** of rule metadata and messages. Edit it, then run
  `npm run gen`; never hand-edit generated files.
- **250 lines per file, maximum**, for everything we write (lockfiles and recorded results
  are exempt). Split along a real seam.
- **No I/O in the core.** `glance-a11y` is `no_std` + `alloc`; the page is reached only
  through the `Host` trait.
- **No test-only code in production paths** (`crates/*/src`, `js/src`).
- **Every fix carries a negative control**: show that the guarding test fails with the fix
  reverted.
- **Performance claims come from committed results** under `bench/`, with the machine,
  browser and Node.js version stated.

## Commit style

Conventional-style subjects, lowercase, naming the area:

```
feat(rules): label-content-name-mismatch
fix(select): a unique ancestor tag beats its attributes
docs(compat): mark the frame functions same
```

If your change alters behaviour a user can observe, add a line under `[Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) in the same pull request.

## Licensing of contributions

There is no CLA and no DCO sign-off requirement.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed
as MIT OR Apache-2.0, without any additional terms or conditions. Do not contribute code you
are not entitled to license this way.

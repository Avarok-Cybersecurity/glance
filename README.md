<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg">
  <img src="assets/mark.svg" alt="glance" height="72">
</picture>

# glance

**An accessibility testing engine with axe-core 4.14.1's interface, whose rules run in Rust
compiled to WebAssembly.**

Same `window.axe` API, options and results object for the rules it implements. On the
differential corpus its results match the reference's field by field, apart from the
differences [docs/COMPAT.md](docs/COMPAT.md) lists. MIT OR Apache-2.0.

[![npm](https://img.shields.io/npm/v/@avarok/glance.svg?style=flat-square&color=5b21b6)](https://www.npmjs.com/package/@avarok/glance)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/glance/ci.yml?style=flat-square&label=CI)](https://github.com/Avarok-Cybersecurity/glance/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=flat-square)](#license)
[![node](https://img.shields.io/badge/node-22-339933.svg?style=flat-square)](#compatibility)
[![axe-core](https://img.shields.io/badge/axe--core%204.14.1-differential%20suite%20passing-5b21b6.svg?style=flat-square)](docs/COMPAT.md)
<!-- BENCH: filled in phase 5 -->

[Quick start](#quick-start) &nbsp;·&nbsp;
[Migrating from axe-core](#migrating-from-axe-core) &nbsp;·&nbsp;
[Benchmarks](#benchmarks) &nbsp;·&nbsp;
[Limits](#what-this-does-not-prove) &nbsp;·&nbsp;
[FAQ](#questions-people-ask) &nbsp;·&nbsp;
[Website: glance.avarok.net](https://glance.avarok.net)

</div>

---

**What it is.** glance checks a web page for accessibility problems against WCAG and
WAI-ARIA, with the public interface of axe-core 4.14.1: `axe.run()`, `axe.configure()`,
`axe.getRules()`, `runPartial`/`finishRun`, frame messaging, reporters, plugins, and the
documented `axe.utils` and `axe.commons` members. Code that calls axe-core gets the same
results object back. Underneath, a collector reads the DOM, computed styles and layout in
one walk into a compact snapshot, and the rules run over that snapshot in a `no_std` Rust
core compiled to `wasm32-unknown-unknown`. The wasm is embedded in one injectable script.

**Status.** Version 0.1.0, not released yet and not yet on npm; build from source (below).
glance implements <!-- RULES --> rules today; [docs/COMPAT.md](docs/COMPAT.md) lists every
rule and API member as **same**, **differs**, **planned** or **absent**. A rule glance does
not implement is absent, never reported as passing.

## Quick start

From source (needs Node.js 22 and the Rust toolchain in `rust-toolchain.toml`):

```sh
git clone https://github.com/Avarok-Cybersecurity/glance.git
cd glance && npm ci && sh scripts/build-wasm.sh && node scripts/build-js.mjs
```

That writes `dist/glance.min.js` (one script that defines `window.axe`) and `dist/index.cjs`
(the package's main export, whose `source` is that script). With Playwright, in an ES
module:

```js
import { chromium } from 'playwright';
import glance from '@avarok/glance'; // or './dist/index.cjs' from a checkout

const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto('https://example.com/');
await page.addScriptTag({ content: glance.source });
const results = await page.evaluate(() => axe.run());
console.log(results.violations.map((v) => `${v.id}: ${v.nodes.length}`));
await browser.close();
```

In a page directly: `<script src="glance.min.js"></script>`, then
`axe.run().then((results) => …)`.

## Migrating from axe-core

Change where the script comes from; nothing that runs in the page changes.

```js
const { source } = require('@avarok/glance'); // was: require('axe-core')
```

The page still sees `window.axe`, and `axe.run`, `axe.configure` and the rest take the same
arguments. Differences a migrating user can hit (full list: [docs/COMPAT.md](docs/COMPAT.md)):

| Area | axe-core 4.14.1 | glance |
|---|---|---|
| Rules | every rule in the package | <!-- RULES --> implemented; naming an absent rule in `runOnly` or `rules` throws the reference's unknown-rule error; a bare `run()` runs fewer rules |
| Message text | the reference's wording | glance's own wording; ids, impacts, tags, targets and result structure match |
| `results.testEngine` | `{ name: "axe-core", … }` | `{ name: "glance", version: <glance version> }`; `axe.version` stays `"4.14.1"` |
| `configure({ standards })` | supported | throws `glance does not support standards overrides yet` |
| Custom checks and rules | JS functions or built-in function ids | JS functions work; a string `evaluate`/`matches` id throws `ReferenceError` |
| `performanceTimer` | per-rule timing lines | glance's own phases: collect, evaluate, report |
| `preload` | preloads assets | accepted, no effect (no implemented rule needs it) |

## Benchmarks

<!-- BENCH: filled in phase 5 -->

The method is in [docs/design/07-bench.md](docs/design/07-bench.md). The black-box profile
that motivated the design, which measured only the reference, is in
[docs/design/06-reference-profile.md](docs/design/06-reference-profile.md).

### How it compares

| | glance | axe-core 4.14.1 |
|---|---|---|
| API | `window.axe`, as axe-core 4.14.1 | `window.axe` |
| Rules | <!-- RULES --> ([COMPAT.md](docs/COMPAT.md)) | the full set |
| Licence | MIT OR Apache-2.0 | MPL-2.0 |
| Mechanism | one page walk into a snapshot; rules in Rust → wasm | rules in JavaScript over the live DOM |
| Speed | <!-- BENCH: filled in phase 5 --> | <!-- BENCH: filled in phase 5 --> |

## What this does not prove

- **No speed claim yet.** Benchmarks are pending; see the section above.
- **The differential corpus is glance's own.** Its pages were written from the specification
  and run under both engines; it is not the reference's test suite. Agreement means every
  case in `conformance/cases/` gives the same results object, except the known differences
  COMPAT.md lists rule by rule, not that every page will.
- **Not every rule exists yet.** Results from a bare `run()` contain fewer rules than the
  reference's; COMPAT.md says which.
- **Chromium only.** CI runs Chromium through Playwright. Firefox and WebKit are untested.
- **W3C ACT test cases** run under both engines in CI; where the reference departs from the
  ACT expectation, glance follows the reference ([docs/COMPAT-ACT.md](docs/COMPAT-ACT.md)).
- **Automated checks find a subset of accessibility problems.** That is as true of glance
  as of the reference; neither replaces testing with people and assistive technology.

## Compatibility

- **Browsers**: Chromium, tested in CI through Playwright 1.65.1. Others untested.
- **Node.js**: 22 for the package's main export and the build scripts.
- **Building**: Rust 1.100.0 (`rust-toolchain.toml`) with the `wasm32-unknown-unknown`
  target. Nothing Rust-related is needed at runtime.
- **Interface level**: axe-core 4.14.1. Every member and rule, with its status:
  [docs/COMPAT.md](docs/COMPAT.md).

## How it works

1. A collector in the page walks the flattened tree once (light DOM, open shadow roots,
   slots) and writes structure, interned attributes, computed styles and layout into flat
   columns.
2. The Rust core (`crates/glance-a11y`, `no_std` + `alloc`) runs every selected rule over
   that snapshot. Shared facts (roles, accessible names, focus, visibility, language) are
   computed once and memoised; anything not in the snapshot is read lazily through one
   `Host` trait.
3. The API layer turns raw results into the axe-compatible results object, applies
   custom rules and checks, and runs the reporter.

Rule metadata and messages live in one file, `rules.json`. Details:
[docs/DESIGN.md](docs/DESIGN.md).

## Questions people ask

**What is glance?** An accessibility testing engine for web pages with the same JavaScript
API as axe-core 4.14.1, whose rules run in Rust compiled to WebAssembly.

**Is glance a drop-in replacement for axe-core?** Not in every case yet. For axe-core
4.14.1 and the rules glance implements, load glance's script instead of axe-core's and the
same calls return the same results object, apart from the differences
[docs/COMPAT.md](docs/COMPAT.md) lists with what is implemented.

**Is glance faster than axe-core?** <!-- BENCH: filled in phase 5 -->

**How do I migrate from axe-core?** Inject glance's `source` where you injected axe-core's.
See [Migrating from axe-core](#migrating-from-axe-core).

**Does it work with tools that inject axe-core for me?** Anything that injects a script
defining `window.axe` and then calls it can use glance's `source`, if the tool lets you
supply the script. glance's own tests drive Playwright directly.

**Can I use it in a commercial or closed-source project?** Yes. glance is MIT OR
Apache-2.0, at your option.

**Is glance based on axe-core's code?** No. It is an independent, clean-room
implementation written from a specification of the public interface, W3C standards and
black-box behaviour. See [NOTICE](NOTICE) and [docs/spec/SOURCES.md](docs/spec/SOURCES.md).

**Is glance affiliated with axe-core's authors?** No. The name axe-core is used only to say
which interface glance is compatible with.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md); it includes the clean-room rule: contributions must
not use axe-core source. Report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md). Everyone taking part follows the
[Code of Conduct](CODE_OF_CONDUCT.md). Changes are recorded in [CHANGELOG.md](CHANGELOG.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed
as above, without any additional terms or conditions.

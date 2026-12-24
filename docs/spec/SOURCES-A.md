# Sources for spec author A (API, options, results, metadata, concepts)

Retrieval date for every online source: **2026-11-29**. Nothing under `lib/` or `locales/` of the
axe-core repository, no source map and no GitHub blob view of implementation code was opened;
`axe.js`/`axe.min.js` were used only by injecting `axe.source` into pages.

## Reference package documentation (MPL-2.0; paraphrased, never copied)

Raw files from `https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/`:

| File | Used for |
|---|---|
| `doc/API.md` | public API, options, context, results (api-*, options-*, results-*) |
| `doc/context.md` | context forms (`options-context.md`) |
| `doc/run-partial.md` | `runPartial`/`finishRun` (`api-frames.md`) |
| `doc/frame-messenger.md` | `frameMessenger` (`api-frames.md`) |
| `doc/plugins.md` | `registerPlugin`, `plugins`, `cleanup` (`api-reporters.md`) |
| `doc/check-message-template.md` | message template syntax (`results-semantics.md`) |
| `doc/check-options.md` | check `options` (`api-configure.md`) |
| `doc/standards-object.md` | `configure({ standards })`, ARIA tables (`concepts-aria-tables.md`) |
| `doc/external-apis.md`, `doc/element-internals.md` | `externalAPIs` (`api-frames.md`) |
| `doc/rule-descriptions.md` | rule impacts and grouping (`rules-metadata.md`) |
| `doc/issue_impact.md` | impact levels |
| `doc/aria-supported.md` | supported roles/attributes notes |
| `doc/developer-guide.md` | virtual nodes, commons, `after`, legacy `isVisible` |
| `doc/backwards-compatibility-doc.md` | selector stability (`results-selectors.md`) |
| `doc/accessibility-supported.md` | background only |
| `CHANGELOG.md` | version history, behaviour changes |

From the installed package `tools/blackbox/node_modules/axe-core/` (4.14.1): `axe.d.ts`
(signatures and types) and `README.md`.

## Consumers of the public API (to see how it is called)

- `@axe-core/playwright` README, `https://github.com/dequelabs/axe-core-npm` (develop branch,
  `packages/playwright/README.md`), MPL-2.0 — usage of `source`, `runPartial`/`finishRun`.
- Lighthouse `core/gather/gatherers/accessibility.js`,
  `https://github.com/GoogleChrome/lighthouse` (main branch), Apache-2.0 — which options and
  results fields a major consumer relies on (`api-reporters.md` § source, `results-shape.md`
  § error). Lighthouse is not part of the reference package.

## Standards (W3C, cited by section)

- WAI-ARIA 1.2, W3C Recommendation 6 June 2023, `https://www.w3.org/TR/wai-aria-1.2/`
- WAI-ARIA 1.3 Editor's Draft (for draft roles/attributes), `https://w3c.github.io/aria/`
- ARIA in HTML (html-aria), W3C Recommendation, `https://www.w3.org/TR/html-aria/`
- HTML-AAM, `https://www.w3.org/TR/html-aam-1.0/`
- Accessible Name and Description Computation 1.2, `https://www.w3.org/TR/accname-1.2/`
- DPUB-ARIA 1.1, `https://www.w3.org/TR/dpub-aria-1.1/`; Graphics ARIA 1.0,
  `https://www.w3.org/TR/graphics-aria-1.0/`
- WCAG 2.2, W3C Recommendation, `https://www.w3.org/TR/WCAG22/`
- HTML Living Standard (focus, `hidden`, `inert`, `details`, `dialog`, browsing contexts),
  `https://html.spec.whatwg.org/`; DOM Standard (shadow trees, slots), `https://dom.spec.whatwg.org/`
- CSS Display 3, CSS Box 4, CSS Overflow 3, CSS Masking 1, CSS Contain 2, CSSOM (`CSS.escape`),
  `https://www.w3.org/TR/`
- BCP 47 / RFC 5646, `https://www.rfc-editor.org/rfc/rfc5646`; IANA Language Subtag Registry,
  `https://www.iana.org/assignments/language-subtag-registry/`
- W3C ACT rules, `https://act-rules.github.io/rules/` (ACT ids in `rules-metadata.md`)
- Deque University rule pages `https://dequeuniversity.com/rules/axe/4.14/<id>` — only for the
  `helpUrl` format.

## Black-box environment

- axe-core 4.14.1 from npm (`tools/blackbox/node_modules/axe-core`), injected via `axe.source`
  with Playwright `context.addInitScript` into every frame.
- Playwright 1.65.1, Chromium HeadlessChrome/159.0.8154.6, viewport 1280×900, Node v22.23.2,
  macOS. No Docker; at most 4 concurrent browsers.
- Harness `tools/blackbox/tmp/h.mjs`: serves in-memory HTML on two loopback ports, origin A =
  `http://127.0.0.1:<p1>`, origin B = `http://localhost:<p2>` (cross-origin frames).
- `tools/blackbox/record.mjs` (shared recorder) for single-file runs.

## Probe scripts (`tools/blackbox/tmp/`, gitignored) and their inputs

Each script builds its pages inline; the inputs are described so they can be recreated.

| Script | Inputs | Outputs used in |
|---|---|---|
| `surface.mjs` | blank page; enumerates `axe` keys, `getRules()`, `getRules(tags)` for the MVP tags | `out-surface.json`; api-*, rules-metadata |
| `uniq.mjs`, `order.mjs`, `order2.mjs` | page with violations for many rules; custom rules added; preload rules | rule/registry order |
| `errors.mjs` | invalid `run` arguments, bad context, bad `runOnly`, unknown reporter, concurrent runs | api-run error table |
| `shape.mjs`, `keys.mjs` | page with `image-alt`, `label`, `color-contrast`, `region` failures; each reporter | `out-shape.txt`; results-shape |
| `agg.mjs`, `agg2.mjs`–`agg4.mjs` | custom rule with checks `a1 a2 / l1 l2 / n1 n2` whose result is read from `data-*` attributes per element (true/false/undefined), with and without `reviewOnFail`, rule/check impacts set or unset | results-semantics tables |
| `throw.mjs` | custom checks/matches that throw, async checks (`this.async()`), `after` functions, check options at rule and global level | results-shape § error, api-configure |
| `targets.mjs`, `targets2.mjs`, `xp.mjs` | elements with unique/duplicate/escaped ids, classes, attributes, URL attributes, nested sections, svg, open/closed shadow roots, same/cross-origin iframes; options `absolutePaths`, `ancestry`, `xpath` | `out-targets.json`; results-selectors |
| `context.mjs` | every context form (string, node, NodeList, include/exclude objects, `fromFrames`, `fromShadowDom`, invalid forms) | options-context |
| `frames.mjs`, `partial2.mjs` | nested same-origin, cross-origin and engine-less frames; `allowedOrigins`, `pingWaitTime`, `frameWaitTime`; `runPartial`/`finishRun` | `out-frames.json`; api-frames |
| `config.mjs`, `custom.mjs`, `rawenv.mjs` | `configure` with branding, locale, rules, checks, standards, `noHtml`, `axeVersion`; custom reporters; raw/rawEnv with `elementRef` | `out-config.txt`; api-configure, api-reporters |
| `misc.mjs` | tag selection, callback forms, sync error callbacks, `utils` calls | options-run, api-run |
| `plugin.mjs` | `registerPlugin`, custom `frameMessenger` (topics logged), `preload`, `externalAPIs` | api-reporters, api-frames |
| `utils.mjs` | `setup`/`teardown`, documented `utils` and `commons` on a mixed page | api-utils, concepts-tree |
| `visible.mjs` | one span per hiding technique (matrix in concepts-visibility) | concepts-visibility |
| `names.mjs`, `names2.mjs` | `accessibleText` over ~70 naming patterns (tables in concepts-accessible-name) | concepts-accessible-name |
| `roles.mjs`, `roles2.mjs`, `roles3.mjs`, `dpub.mjs` | every HTML element/`input` type; `role` values with case, whitespace, multiple tokens, abstract, DPUB, 1.3 roles; presentational conflicts; header/footer/section/th contexts | `out-roles.json`; concepts-roles |
| `focus.mjs` | focusable/tab-order cases; `isValidLang`/`getBaseLang` values | concepts-focus-lang |
| `lang.mjs` | `html lang`, `p lang` and `xml:lang` with ~30 values through the language rules | concepts-focus-lang |
| `std.mjs` | `axe.utils.getStandards()` summarised as one row per role/attribute (flags only) | `out-std.json`; concepts-aria-tables |

Other scripts in that directory belong to spec authors B and C (`SOURCES-B.md`, `SOURCES-C.md`).

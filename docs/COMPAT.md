# Compatibility with axe-core 4.14.1

glance matches the public interface of axe-core 4.14.1 as specified in
[docs/spec/](spec/00-index.md). This page lists every public function and every rule, and says
whether glance behaves the same or how it differs. "Same" means the differential suite
compares the results object field by field and finds no difference, apart from the
human-readable strings, which glance writes in its own words.

Status markers: **same**; **differs** (how is stated); **planned** (in the MVP, not built
yet); **absent** (not implemented; using it throws, never silently passes).

## Functions and properties

| Member | Status | Notes |
|---|---|---|
| `axe.run(context?, options?, callback?)` | **same** | all call forms, argument errors, concurrency error and callback timing (vitest; differential suite for results). Frames are tested in messaging mode when the engine is loaded in them: same- and cross-origin, nested, `fromFrames`, excluded and hidden frames (differential `frames/`). The `setup()` tree is discarded when a run ends |
| `axe.configure(spec)` | **same** | `branding`, `reporter`, `checks` (`enabled`, `options`; options replace), `rules` (`enabled`, `impact`, `tags`, `reviewOnFail`, `metadata`, `any`/`all`/`none`), `disableOtherRules`, `axeVersion`/`ver`, `noHtml`, `allowedOrigins`, `locale` (rule `description`/`help`, check messages and `failureSummaries`, merged over glance's own wording by id). `locale` **differs** in one point: a locale naming a rule or check glance does not know throws `Locale provided for unknown rule: "<id>"` (or check) |
| `axe.configure({ standards })` | differs | throws `glance does not support standards overrides yet`; listed so its absence is explicit |
| `axe.configure` custom checks/rules with JS `evaluate`/`matches`/`after` | **same** | evaluated in the API layer after the core pass and merged in registry order (built-ins, then custom rules in the order added); `this.data`, `this.relatedNodes`, `this.async`; a throwing `evaluate`/`matches` gives the rule `error` and an `error-occurred` node. A built-in rule whose check list changes or names a JS check runs its core checks raw and its JS checks here. **differs**: a string `evaluate`/`matches` (a built-in function id) throws `ReferenceError` since glance's functions are compiled; overriding `selector`, `matches`, `excludeHidden` or `pageLevel` of a built-in rule, per-rule check `options` on a built-in rule, and check `matches` throw `glance does not support … yet`; `after` steps of built-in checks across frames are not run (no implemented rule has one) |
| `axe.reset()` | **same** | |
| `axe.resetLocale()` | **same** | restores glance's own messages |
| `axe.getRules(tags?)` | **same** | returns only rules glance implements |
| `axe.setup(node?)`, `axe.teardown()` | **same** | returns the root virtual node; a second `setup` throws the documented message; `axe._tree` holds the tree until `teardown` or the end of a run |
| `axe.runPartial`, `axe.finishRun` | **same** | partial results in the documented shape (`{ results: [{ id, result: 'inapplicable', pageLevel, impact: null, nodes: [{ any, all, none, node }] }], frames, environmentData }`, checks `{ id, data, result?, relatedNodes }`); differential suite runs every case through a runPartial-per-frame / finishRun-in-a-blank-page driver. With `elementRef`, finishRun gives top-window nodes `element: null`. Impacts and `reviewOnFail` come from the finishing window's configuration |
| `axe.frameMessenger({ open, post })` | **same** | default messenger is `postMessage` with JSON strings, checked against each frame's `allowedOrigins`; an opaque origin (`about:blank`, `srcdoc`) matches no `<same_origin>` frame, as observed; `reset()` reinstalls the default |
| `axe.utils.getFrameContexts` | **same** | frames in context, hidden frames left out; `[]` with `iframes: false` |
| `axe.externalAPIs` | **same** | `run` waits for `getElementInternals` (timeout `Timeout called for elementInternals`); the answer is held for the core but not yet read by any implemented rule |
| `axe.addReporter`, `getReporter`, `hasReporter`; reporters `v1`, `v2`, `raw`, `rawEnv`, `no-passes` | **same** | v1, v2 and no-passes are in the differential suite |
| `axe.registerPlugin`, `axe.plugins`, `axe.cleanup` | **same** | plugin commands are registered as frame-messenger topics; `cleanup` runs every instance's `cleanup`, then each frame's |
| `axe.version` | differs | `"4.14.1"`, the interface level glance matches, so `configure({ axeVersion })` checks behave the same; glance's own version is in `testEngine` |
| `results.testEngine` | differs | `{ name: "glance", version: <glance version> }` |
| `axe.source` | **same** | the npm export `source` is dist/glance.min.js: the whole engine as one injectable script, wasm embedded |
| `axe.utils`: `getElementSource`, `shadowSelect`, `shadowSelectAll`, `getStandards`, `isContextSpec`, `isContextObject`, `isContextProp`, `isLabelledFramesSelector`, `isLabelledShadowDomSelector`, `normalizeRunOptions`, `uuid`, `serializeError`, `RuleError`, `DqElement`, `nodeSerializer`, `querySelectorAll`, `getRule`, `getFlattenedTree`, `getNodeFromTree`, `queue`, `sendCommandToFrame`, `toArray` | **same** | `querySelectorAll` (and custom rule `selector`) supports type, `*`, `#id`, `.class`, attribute selectors (presence, `=`, `^=`, `$=`, `*=`), `:not()`, descendant and child combinators and comma lists over the flattened tree; other syntax throws. **differs**: `getStandards().htmlElms` is `{}` (glance keeps element rules as code); `nodeSerializer.update` with custom functions throws; `getRule` lists `selector`/`matches` only for custom rules |
| `axe.commons.aria`: `getRoleType`, `implicitRole`, `label` | **same** | answered by the core's facts (concepts-roles.md, concepts-accessible-name.md) for elements of the `setup()` tree; `getRoleType` also takes a role name; `label` is the `aria-labelledby` text, else `aria-label`, else `null`. Chromium vitest covers the documented examples |
| `axe.commons.dom`: `getComposedParent`, `getRootNode` | **same** | flattened-tree parent; document or open shadow root |
| `axe.commons.dom`: `isFocusable`, `isNativelyFocusable` | **same** | the core's focus facts (concepts-focus-lang.md) |
| `axe.commons.dom.isVisible(el, screenReader?)` | differs | without `screenReader` it is the core's "visible on screen" notion, so `visibility:collapse`, closed `<details>` content and `content-visibility:hidden` content read as not visible where the reference's legacy test says visible; with `screenReader` it is rendered and not under `aria-hidden` (opacity, clipping, position and `inert` ignored), as documented |
| `axe.commons.dom.getNodeGrid` | absent | its cells are opaque in the reference; no documented use |
| `axe.commons.text.accessibleText` | **same** | the core's accessible-name computation with `inControlContext` / `inLabelledByContext` |
| undocumented `axe.*`, `axe.utils.*`, `axe.commons.*` members | absent | not part of the public interface |

## Options

All run options in spec/options-run.md (`runOnly`, `rules`, `reporter`, `resultTypes`,
`selectors`, `ancestry`, `xpath`, `absolutePaths`, `iframes`, `elementRef`, `frameWaitTime`,
`pingWaitTime`, `preload`, `performanceTimer`) and every context form in
spec/options-context.md: **same**, including frame contexts. `performanceTimer` prints glance's
own phases (collect, evaluate, report), not the reference's per-rule lines. `preload` is
accepted and has no effect: no implemented rule needs preloaded assets.

The differential suite runs every case three times: with `runOnly` set to the case's rule (or the
rules its sidecar names), as a bare `run()`, and with `runOnly` through runPartial/finishRun. A bare run executes more rules in the reference than in glance, so in that mode
both results objects are first restricted to the rules `getRules()` lists, and then compared.

## Rules

The MVP is the 70 rules tagged wcag2a, wcag2aa, wcag21a, wcag21aa or wcag22aa
(spec/00-index.md lists them). All 70 are **planned**. The other 35 rules are **absent**:
best-practice rules, experimental rules, AAA rules, and deprecated rules without a WCAG A/AA
tag. A bare `run()` therefore runs fewer rules than the reference does. Naming an absent rule
in `runOnly` or `rules` throws the reference's unknown-rule error.

The table below is generated from rules.json by scripts/gen-rules.mjs (CI checks it is
fresh). A rule is **same** once it agrees 100% with the reference in the differential suite
(conformance/differential/); the ACT cases are a further gate still to be wired.

<!-- rules:begin (generated by scripts/gen-rules.mjs from rules.json) -->
| Rule | Impact | Default | Status | Notes |
|---|---|---|---|---|
| `area-alt` | critical | yes | planned |  |
| `aria-allowed-attr` | critical | yes | **same** | differential suite: 100%; ACT 5c01ea: see ACT Rules departures |
| `aria-braille-equivalent` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-command-name` | serious | yes | **same** | differential suite: 100%; ACT 97a4e1: see ACT Rules departures |
| `aria-conditional-attr` | serious | yes | **same** | differential suite: 100%; ACT 5c01ea: see ACT Rules departures |
| `aria-deprecated-role` | minor | yes | **same** | differential suite: 100%; ACT 674b10: see ACT Rules departures |
| `aria-hidden-body` | critical | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-hidden-focus` | serious | yes | **same** | differential suite: 100%; ACT 6cfa84: see ACT Rules departures |
| `aria-input-field-name` | serious | yes | **same** | differential suite: 100%; ACT e086e5: see ACT Rules departures |
| `aria-meter-name` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-progressbar-name` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-prohibited-attr` | serious | yes | **same** | differential suite: 100%; ACT 5c01ea: see ACT Rules departures |
| `aria-required-attr` | critical | yes | **same** | differential suite: 100%; ACT 4e8ab6: see ACT Rules departures |
| `aria-required-children` | critical | yes | **same** | differential suite: 100%; ACT bc4a75, ff89c9: see ACT Rules departures |
| `aria-required-parent` | critical | yes | **same** | differential suite: 100%; ACT ff89c9: see ACT Rules departures |
| `aria-roledescription` | serious | no | **same** | differential suite: 100%; no ACT rule |
| `aria-roles` | critical | yes | **same** | differential suite: 100%; ACT 674b10: see ACT Rules departures |
| `aria-tab-name` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-toggle-field-name` | serious | yes | **same** | differential suite: 100%; ACT e086e5: see ACT Rules departures |
| `aria-tooltip-name` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `aria-valid-attr-value` | critical | yes | **same** | differential suite: 100%; ACT 6a7281: see ACT Rules departures |
| `aria-valid-attr` | critical | yes | **same** | differential suite: 100%; ACT 5f99a7: see ACT Rules departures |
| `audio-caption` | critical | no | planned |  |
| `autocomplete-valid` | serious | yes | **same** | differential suite: 100%; ACT 73f2c2: see ACT Rules departures |
| `avoid-inline-spacing` | serious | yes | planned |  |
| `blink` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `button-name` | critical | yes | **same** | differential suite: 100%; ACT 97a4e1, m6b1q3: see ACT Rules departures |
| `bypass` | serious | yes | planned |  |
| `color-contrast` | serious | yes | planned |  |
| `css-orientation-lock` | serious | no | planned |  |
| `definition-list` | serious | yes | planned |  |
| `dlitem` | serious | yes | planned |  |
| `document-title` | serious | yes | **same** | differential suite: 100%; ACT 2779a5: see ACT Rules departures |
| `duplicate-id-aria` | critical | yes | planned |  |
| `form-field-multiple-labels` | moderate | yes | **same** | differential suite: 100%; no ACT rule |
| `frame-focusable-content` | serious | yes | planned |  |
| `frame-tested` | critical | yes | **same** | differential suite: 100%; no ACT rule |
| `frame-title-unique` | serious | yes | planned |  |
| `frame-title` | serious | yes | planned |  |
| `html-has-lang` | serious | yes | **same** | differential suite: 100%; ACT b5c3f8: see ACT Rules departures |
| `html-lang-valid` | serious | yes | planned |  |
| `html-xml-lang-mismatch` | moderate | yes | planned |  |
| `image-alt` | critical | yes | **same** | differential suite: 100%; ACT 23a2a8: see ACT Rules departures |
| `input-button-name` | critical | yes | **same** | differential suite: 100%; ACT 97a4e1: see ACT Rules departures |
| `input-image-alt` | critical | yes | planned |  |
| `label-content-name-mismatch` | serious | yes | **same** | differential suite: 100%; ACT 2ee8b8: see ACT Rules departures |
| `label` | critical | yes | **same** | differential suite: 100%; ACT e086e5: see ACT Rules departures |
| `link-in-text-block` | serious | yes | planned |  |
| `link-name` | serious | yes | **same** | differential suite: 100%; ACT c487ae: see ACT Rules departures |
| `list` | serious | yes | planned |  |
| `listitem` | serious | yes | planned |  |
| `marquee` | serious | yes | planned |  |
| `meta-refresh` | critical | yes | planned |  |
| `meta-viewport` | moderate | yes | planned |  |
| `nested-interactive` | serious | yes | **same** | differential suite: 100%; ACT 307n5z: see ACT Rules departures |
| `no-autoplay-audio` | moderate | yes | planned |  |
| `object-alt` | serious | yes | planned |  |
| `p-as-heading` | serious | no | planned |  |
| `role-img-alt` | serious | yes | planned |  |
| `scrollable-region-focusable` | serious | yes | planned |  |
| `select-name` | critical | yes | **same** | differential suite: 100%; ACT e086e5: see ACT Rules departures |
| `server-side-image-map` | minor | yes | planned |  |
| `summary-name` | serious | yes | **same** | differential suite: 100%; no ACT rule |
| `svg-img-alt` | serious | yes | planned |  |
| `table-fake-caption` | serious | no | planned |  |
| `target-size` | serious | no | planned |  |
| `td-has-header` | critical | no | planned |  |
| `td-headers-attr` | serious | yes | planned |  |
| `th-has-data-cells` | serious | yes | planned |  |
| `valid-lang` | serious | yes | planned |  |
| `video-caption` | critical | yes | planned |  |
<!-- rules:end -->

## ACT Rules departures

<!-- act:begin (generated by conformance/act/run.mjs --write-compat) -->
ACT Rules at act-rules.github.io commit `50d2bede1ee7`, every case of an ACT rule that maps to an
implemented glance rule. The reference departs from the ACT expectation on the cases below; glance
follows the reference. "Consistent" is ACT's own test: a failed example not reported passed or
inapplicable, a passed or inapplicable example not reported failed.

| ACT rule | Case | Expected | Reference | Consistent |
|---|---|---|---|---|
| 2ee8b8 Visible label is part of accessible name | passed-5 | passed | cantTell | yes |
| 2ee8b8 Visible label is part of accessible name | passed-6 | passed | failed | no |
| 2ee8b8 Visible label is part of accessible name | passed-15 | passed | failed | no |
| 4e8ab6 Element with role attribute has required states and properties | inapplicable-2 | inapplicable | passed | yes |
| 6a7281 ARIA state or property has valid value | inapplicable-3 | inapplicable | cantTell | yes |
| 6cfa84 Element with aria-hidden has no content in sequential focus navigation | failed-6 | failed | cantTell | yes |
| 6cfa84 Element with aria-hidden has no content in sequential focus navigation | passed-4 | passed | cantTell | yes |
| 73f2c2 Autocomplete attribute has valid value | inapplicable-7 | inapplicable | passed | yes |
| 97a4e1 Button has non-empty accessible name | inapplicable-3 | inapplicable | passed | yes |
| 97a4e1 Button has non-empty accessible name | inapplicable-5 | inapplicable | passed | yes |
| b5c3f8 HTML page has lang attribute | inapplicable-2 | inapplicable | failed | no |
| bc4a75 ARIA required owned elements | failed-10 | failed | inapplicable | no |
| bc4a75 ARIA required owned elements | inapplicable-4 | inapplicable | passed | yes |
| bc4a75 ARIA required owned elements | passed-7 | passed | inapplicable | yes |
| bc4a75 ARIA required owned elements | passed-8 | passed | inapplicable | yes |
| bc4a75 ARIA required owned elements | passed-9 | passed | inapplicable | yes |
| c487ae Link has non-empty accessible name | inapplicable-1 | inapplicable | passed | yes |
| c487ae Link has non-empty accessible name | passed-2 | passed | inapplicable | yes |
| c487ae Link has non-empty accessible name | passed-3 | passed | inapplicable | yes |
| e086e5 Form field has non-empty accessible name | inapplicable-3 | inapplicable | passed | yes |
| ff89c9 ARIA required context role | inapplicable-5 | inapplicable | passed | yes |
<!-- act:end -->

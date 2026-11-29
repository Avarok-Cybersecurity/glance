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
| `axe.run(context?, options?, callback?)` | **same** | all call forms, argument errors, concurrency error and callback timing (vitest; differential suite for results). Frame content is not tested yet: a context that selects inside frames (`fromFrames`, multi-level arrays) throws `glance does not test frame content yet; select elements of this document only` |
| `axe.configure(spec)` | **same** | `branding`, `reporter`, `checks` (`enabled`, `options`; options replace), `rules` (`enabled`, `impact`, `tags`, `reviewOnFail`, `metadata`), `disableOtherRules`, `axeVersion`/`ver`, `noHtml`, `allowedOrigins`. `locale` **differs**: throws `glance does not support locale yet` |
| `axe.configure({ standards })` | differs | throws `glance does not support standards overrides yet`; listed so its absence is explicit |
| `axe.configure` custom checks/rules with JS `evaluate`/`matches` | differs | throws `glance does not support custom rules (\`id\`) yet` (or custom checks, or an unknown field) until built; planned: run in the API layer after the core pass |
| `axe.reset()` | **same** | |
| `axe.resetLocale()` | planned | |
| `axe.getRules(tags?)` | **same** | returns only rules glance implements |
| `axe.setup(node?)`, `axe.teardown()` | planned | |
| `axe.runPartial`, `axe.finishRun` | planned | partial results are glance's own shape; they are opaque to callers in the reference too |
| `axe.frameMessenger({ open, post })` | planned | |
| `axe.utils.getFrameContexts` | planned | |
| `axe.externalAPIs` | planned | |
| `axe.addReporter`, `getReporter`, `hasReporter`; reporters `v1`, `v2`, `raw`, `rawEnv`, `no-passes` | **same** | v1, v2 and no-passes are in the differential suite |
| `axe.registerPlugin`, `axe.plugins`, `axe.cleanup` | planned | |
| `axe.version` | differs | `"4.14.1"`, the interface level glance matches, so `configure({ axeVersion })` checks behave the same; glance's own version is in `testEngine` |
| `results.testEngine` | differs | `{ name: "glance", version: <glance version> }` |
| `axe.source` | **same** | the npm export `source` is dist/glance.min.js: the whole engine as one injectable script, wasm embedded |
| `axe.utils`: `getElementSource`, `shadowSelect`, `shadowSelectAll`, `getStandards`, `isContextSpec`, `isContextObject`, `isContextProp`, `isLabelledFramesSelector`, `isLabelledShadowDomSelector`, `normalizeRunOptions`, `uuid`, `serializeError`, `RuleError`, `DqElement`, `nodeSerializer`, `querySelectorAll`, `getRule`, `getFlattenedTree`, `getNodeFromTree`, `queue`, `sendCommandToFrame`, `toArray` | planned | |
| `axe.commons.aria`: `getRoleType`, `implicitRole`, `label` | planned | |
| `axe.commons.dom`: `isFocusable`, `isNativelyFocusable`, `isVisible`, `getComposedParent`, `getRootNode` | planned | |
| `axe.commons.dom.getNodeGrid` | absent | its cells are opaque in the reference; no documented use |
| `axe.commons.text.accessibleText` | planned | |
| undocumented `axe.*`, `axe.utils.*`, `axe.commons.*` members | absent | not part of the public interface |

## Options

All run options in spec/options-run.md (`runOnly`, `rules`, `reporter`, `resultTypes`,
`selectors`, `ancestry`, `xpath`, `absolutePaths`, `iframes`, `elementRef`, `frameWaitTime`,
`pingWaitTime`, `preload`, `performanceTimer`) and every context form in
spec/options-context.md: **planned**, same behaviour. `performanceTimer` prints glance's
own phases (collect, evaluate, report), not the reference's per-rule lines.

The utils `getElementSource`, `isContextSpec` and `normalizeRunOptions` are present now;
the others in the table above are still planned.

The differential suite runs every case twice: with `runOnly` set to the case's rule, and as a
bare `run()`. A bare run executes more rules in the reference than in glance, so in that mode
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
| `area-alt` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `aria-allowed-attr` | critical | yes | planned |  |
| `aria-braille-equivalent` | serious | yes | planned |  |
| `aria-command-name` | serious | yes | planned |  |
| `aria-conditional-attr` | serious | yes | planned |  |
| `aria-deprecated-role` | minor | yes | planned |  |
| `aria-hidden-body` | critical | yes | planned |  |
| `aria-hidden-focus` | serious | yes | planned |  |
| `aria-input-field-name` | serious | yes | planned |  |
| `aria-meter-name` | serious | yes | planned |  |
| `aria-progressbar-name` | serious | yes | planned |  |
| `aria-prohibited-attr` | serious | yes | planned |  |
| `aria-required-attr` | critical | yes | planned |  |
| `aria-required-children` | critical | yes | planned |  |
| `aria-required-parent` | critical | yes | planned |  |
| `aria-roledescription` | serious | no | planned |  |
| `aria-roles` | critical | yes | planned |  |
| `aria-tab-name` | serious | yes | planned |  |
| `aria-toggle-field-name` | serious | yes | planned |  |
| `aria-tooltip-name` | serious | yes | planned |  |
| `aria-valid-attr-value` | critical | yes | planned |  |
| `aria-valid-attr` | critical | yes | planned |  |
| `audio-caption` | critical | no | **same** | differential suite: 100%; ACT cases not run yet |
| `autocomplete-valid` | serious | yes | planned |  |
| `avoid-inline-spacing` | serious | yes | planned |  |
| `blink` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `button-name` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `bypass` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `color-contrast` | serious | yes | planned |  |
| `css-orientation-lock` | serious | no | planned |  |
| `definition-list` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `dlitem` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `document-title` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `duplicate-id-aria` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `form-field-multiple-labels` | moderate | yes | planned |  |
| `frame-focusable-content` | serious | yes | planned |  |
| `frame-title-unique` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `frame-title` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `html-has-lang` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `html-lang-valid` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `html-xml-lang-mismatch` | moderate | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `image-alt` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `input-button-name` | critical | yes | planned |  |
| `input-image-alt` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `label-content-name-mismatch` | serious | yes | planned |  |
| `label` | critical | yes | planned |  |
| `link-in-text-block` | serious | yes | planned |  |
| `link-name` | serious | yes | planned |  |
| `list` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `listitem` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `marquee` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `meta-refresh` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `meta-viewport` | moderate | yes | planned |  |
| `nested-interactive` | serious | yes | planned |  |
| `no-autoplay-audio` | moderate | yes | planned |  |
| `object-alt` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `p-as-heading` | serious | no | **same** | differential suite: 100%; ACT cases not run yet |
| `role-img-alt` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `scrollable-region-focusable` | serious | yes | planned |  |
| `select-name` | critical | yes | planned |  |
| `server-side-image-map` | minor | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `summary-name` | serious | yes | planned |  |
| `svg-img-alt` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `table-fake-caption` | serious | no | **same** | differential suite: 100%; ACT cases not run yet |
| `target-size` | serious | no | planned |  |
| `td-has-header` | critical | no | **same** | differential suite: 100%; ACT cases not run yet |
| `td-headers-attr` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `th-has-data-cells` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `valid-lang` | serious | yes | **same** | differential suite: 100%; ACT cases not run yet |
| `video-caption` | critical | yes | **same** | differential suite: 100%; ACT cases not run yet |
<!-- rules:end -->

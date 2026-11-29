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
| `axe.run(context?, options?, callback?)` | planned | all seven call forms, argument errors, concurrency error, callback timing as in spec/api-run.md |
| `axe.configure(spec)` | planned | `branding`, `reporter`, `checks` (options replace, as in the reference), `rules`, `locale`, `axeVersion`, `noHtml`, `allowedOrigins` |
| `axe.configure({ standards })` | differs | throws `glance does not support standards overrides yet`; listed so its absence is explicit |
| `axe.configure` custom checks/rules with JS `evaluate`/`matches` | planned | run in the API layer against real elements after the core pass; same results, not accelerated |
| `axe.reset()`, `axe.resetLocale()` | planned | |
| `axe.getRules(tags?)` | planned | returns only rules glance implements |
| `axe.setup(node?)`, `axe.teardown()` | planned | |
| `axe.runPartial`, `axe.finishRun` | planned | partial results are glance's own shape; they are opaque to callers in the reference too |
| `axe.frameMessenger({ open, post })` | planned | |
| `axe.utils.getFrameContexts` | planned | |
| `axe.externalAPIs` | planned | |
| `axe.addReporter`, `getReporter`, `hasReporter`; reporters `v1`, `v2`, `raw`, `rawEnv`, `no-passes` | planned | |
| `axe.registerPlugin`, `axe.plugins`, `axe.cleanup` | planned | |
| `axe.version` | differs | `"4.14.1"`, the interface level glance matches, so `configure({ axeVersion })` checks behave the same; glance's own version is in `testEngine` |
| `results.testEngine` | differs | `{ name: "glance", version: <glance version> }` |
| `axe.source` | planned | the whole engine as one injectable script, wasm embedded |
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

## Rules

The MVP is the 70 rules tagged wcag2a, wcag2aa, wcag21a, wcag21aa or wcag22aa
(spec/00-index.md lists them). All 70 are **planned**. The other 35 rules are **absent**:
best-practice rules, experimental rules, AAA rules, and deprecated rules without a WCAG A/AA
tag. A bare `run()` therefore runs fewer rules than the reference does. Naming an absent rule
in `runOnly` or `rules` throws the reference's unknown-rule error.

This table is regenerated from rules.json once the registry exists, and each rule's
status changes to **same** only when it passes the differential suite and the ACT cases.

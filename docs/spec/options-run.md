# Run options

The options argument of `run`, `runPartial` and `finishRun`. Every key passed is echoed into
`results.toolOptions` (unknown keys included), with `runOnly` in normalised object form and
`reporter` added (**obs**: `{ runOnly: ['image-alt'], resultTypes: ['violations'], xpath: true,
foo: 'bar' }` → `toolOptions` `{ runOnly: { type: 'rule', values: ['image-alt'] }, resultTypes:
['violations'], xpath: true, foo: 'bar', reporter: 'v1' }`; with no options `toolOptions` is
`{ reporter: 'v1' }`).

| Option | Default | Meaning |
|---|---|---|
| `runOnly` | — | restrict to listed rules or tags |
| `rules` | — | per-rule `{ enabled }` overrides |
| `reporter` | configured default (`v1`) | reporter name (`api-reporters.md`) |
| `resultTypes` | — | groups that keep all nodes; others keep at most one node per rule |
| `selectors` | `true` | include node `target` |
| `ancestry` | `false` | include node `ancestry` |
| `xpath` | `false` | include node `xpath` |
| `absolutePaths` | `false` | `target` selectors as full paths from `html` |
| `iframes` | `true` | test frame content |
| `elementRef` | `false` | include `element` (the live DOM element) on nodes and related nodes |
| `frameWaitTime` | `60000` | ms to wait for a frame's results before the run rejects |
| `preload` | `true` | `true`/`false` or `{ assets: [...], timeout? }` |
| `performanceTimer` | `false` | log timing to the console |
| `pingWaitTime` | `500` | ms to wait for a frame to answer the ping; `0` skips the ping |
| `fast` | absent: exact | **glance only**: `true` turns on fast mode; any value but a boolean throws |

## `runOnly`

Accepted forms, all normalised to `{ type: 'rule' | 'tag', values: string[] }` (**obs**):

| Input | Normalised |
|---|---|
| `'image-alt'` (a registered rule id) | `{ type: 'rule', values: ['image-alt'] }` |
| `'wcag2aa'` (not a rule id) | `{ type: 'tag', values: ['wcag2aa'] }` |
| `['image-alt', 'label']` (every entry a rule id) | `{ type: 'rule', … }` |
| `['wcag2a', 'wcag2aa']` (no entry a rule id) | `{ type: 'tag', … }` |
| `['wcag2a', 'image-alt']` (mixed) | throws `Error` `runOnly cannot be both rules and tags` |
| `{ type: 'rules', values }` / `{ type: 'tags', values }` | type becomes `rule` / `tag` |
| `{ type: 'foo', values }` | throws `Error` `Unknown runOnly type 'foo'` |
| `[]`, `{ type: 'tag', values: [] }`, `{ type: 'tag' }` | throws `Error` `runOnly.values must be a non-empty array` |
| `{ type: 'rule', values: ['nope-rule'] }` | throws `Error` ``unknown rule `nope-rule` in options.runOnly`` |
| `['nope-rule']` (unknown id in array form) | treated as a **tag**; no error; zero rules run |
| `5` (not string/array/object) | ignored; default rule set runs |

Errors are thrown before any work starts and reject the promise (or reach the callback).

### Rule selection

Let *R* be the registered rules in registry order.

- **No `runOnly`**: run every rule whose `enabled` is `true`, then apply `rules` overrides
  (`enabled: true` adds a disabled rule, `enabled: false` removes one).
- **Type `rule`**: run exactly the listed rules, whether or not they are enabled by default
  (**obs** `runOnly: ['target-size']` runs the disabled `target-size`). The `rules` option is
  **ignored** in this mode (**obs**: adding `region: { enabled: true }` did not add it;
  `region: { enabled: false }` did not remove a listed `region`).
- **Type `tag`**: run every rule that has at least one of the tags, **ignoring** the rule's
  default `enabled` flag (**obs** `wcag22aa` runs the disabled `target-size`), **except** that a
  rule tagged `experimental` is excluded unless `experimental` is one of the requested tags, and
  a rule tagged `deprecated` is excluded unless `deprecated` is requested (**obs**: `wcag2a`
  runs 57 rules, omitting `aria-roledescription`, `audio-caption`, `p-as-heading`,
  `table-fake-caption`, `td-has-header`; `['wcag2a','experimental']` includes the experimental
  ones; `['deprecated']` runs exactly the five deprecated rules; `['wcag2a-obsolete']` runs none
  because both such rules are deprecated). Then `rules` overrides apply: `enabled: false` removes,
  `enabled: true` adds rules that lack the tags (**obs** `{ runOnly: tag wcag2a, rules:
  { 'image-alt': false, region: true } }` → `region` runs, `image-alt` does not).
- Tag matching is exact and case-sensitive; any tag string works (`cat.color` → the three
  `cat.color` rules).

## `rules`

`{ [ruleId]: { enabled: boolean } }`. An id that is not registered throws
``unknown rule `<id>` in options.rules`` (**obs**). `{}` is accepted. Only `enabled` has an effect
in 4.14.1.

## `resultTypes`

Array of group names (`violations`, `incomplete`, `passes`, `inapplicable`). For every group not
listed, each rule in that group keeps only its first node (**obs**: two failing images with
`resultTypes: ['passes']` → `violations[0].nodes` has one node, the first in document order;
passes keep both). Groups are never removed; rules are never dropped. This exists so expensive
selector generation can be skipped.

## `selectors`, `ancestry`, `xpath`, `absolutePaths`, `elementRef`

Shape effects on every node and related node (**obs**; generation rules in
`results-selectors.md`):

- `selectors: false` → node has no `target` key; related nodes have only `html`.
- `ancestry: true` → `ancestry` key; `xpath: true` → `xpath` key.
- `elementRef: true` → `element` key holding the DOM element (top window only; frame nodes and
  `finishRun` cannot carry live elements).
- Node key order with everything on: `any, all, none, impact, html, element, target, ancestry,
  xpath, failureSummary`. Related node: `html, element, target, ancestry, xpath`.
- `absolutePaths: true` changes `target` (not `ancestry`) to a path from `html` (see
  `results-selectors.md`).

## `iframes`

`false` → frames are not contacted and every in-context frame is reported by `frame-tested` as
`incomplete`; `getFrameContexts` returns `[]` (**obs**).

## `frameWaitTime`, `pingWaitTime`

See `api-frames.md`. A frame that answered the ping but did not deliver results within
`frameWaitTime` ms makes the run reject with `Axe in frame timed out: <frame selector>`.

## `preload`

`true` (default): preload the assets that enabled rules declare a need for. `false`: skip.
Object form `{ assets: string[], timeout?: number }` with assets `cssom` (parsed style sheets,
including cross-origin ones fetched over the network) and `media` (media element metadata);
`timeout` default 10000 ms. Rules that need preloaded assets in 4.14.1 are
`css-orientation-lock` (cssom) and `no-autoplay-audio` (media); those rules run **after** all
others, which is why they appear last in results (**obs**). Unrecognised asset names, a non-array
`assets`, or an object without `assets` did not cause an error (**obs**).

## `performanceTimer`

When `true`, timing lines are written to `console.log` during the run. Observed line forms
(numbers replaced by N): `gather for <ruleId> (<n> nodes): Nms` and `Measure <mark> took Nms` for
marks such as `rule_<ruleId>`, `rule_<ruleId>#gather`, `rule_<ruleId>#matches`,
`runchecks_<ruleId>`, `audit_start_to_end`, `audit.after`, `reporter`, `axe`. Exact text is
informational, not a compatibility requirement.

## `fast` (glance only)

Not an axe-core 4.14.1 option, so the reference has no observed behaviour to match. `true` turns
on fast mode, `false` or absent runs exact mode, and any other value throws `Error`
`options.fast must be a boolean` before any work starts (in `run`, `runPartial` and
`finishRun`). Like every key, it is echoed into `toolOptions`, and the run sends it to frames.

<!-- fast:begin (generated by scripts/gen-fast.mjs from conformance/fast/trades.json) -->
Fast mode (`axe.run(context, { fast: true })`, a glance option axe-core does not have) may
trade exactness for speed: it may miss findings or report them as incomplete, and it never
reports a violation that exact mode would not. Without `fast`, or with `fast: false`, a run
is in exact mode, the one compared with axe-core 4.14.1.
It currently makes 2 trades, listed in [COMPAT-FAST.md](../COMPAT-FAST.md).
<!-- fast:end -->

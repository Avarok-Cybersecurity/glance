# Results object: shape

Produced by the `v1` (default) and `v2` reporters. Key order below is the observed insertion
order (**obs**); JSON consumers often compare serialisations, so keep it.

```
{
  testEngine:      { name: 'axe-core', version: '4.14.1' },
  testRunner:      { name: 'axe' },
  testEnvironment: { userAgent, windowWidth, windowHeight, orientationAngle?, orientationType? },
  timestamp:       '2026-11-29T20:06:13.479Z',
  url:             'http://127.0.0.1:62877/s',
  toolOptions:     { ...options as passed, runOnly normalised, reporter },
  inapplicable:    [RuleResult],
  passes:          [RuleResult],
  incomplete:      [RuleResult],
  violations:      [RuleResult]
}
```

- `testEnvironment.userAgent` is `navigator.userAgent`; `windowWidth`/`windowHeight` are the
  window's inner size (**obs** 1280×900 for a 1280×900 viewport); `orientationAngle` and
  `orientationType` come from `screen.orientation` and are omitted when it is unavailable
  (**obs** `0`, `'landscape-primary'`).
- `timestamp` is an ISO 8601 UTC string with milliseconds (`Date.prototype.toISOString` form),
  for when analysis completed (docs). `url` is the top window's
  `location.href`. In `finishRun` both come from the top window's partial result.
- `toolOptions`: see `options-run.md`.
- `no-passes` keeps only `violations` (the other three group keys are absent).

## RuleResult

```
{ id, impact, tags, description, help, helpUrl, nodes: [NodeResult], error? }
```

- `impact`: rule-level impact, the same value in every group the rule appears in
  (`results-semantics.md`); `null` when the rule has no failing or cantTell nodes.
- `tags`: the rule's tags. `description`, `help`: localisable strings. `helpUrl`: see
  `api-configure.md`.
- A rule appears in every group in which it has nodes; one rule can appear in `violations`,
  `passes` and `incomplete` at once, each time with only the nodes of that outcome.
- A rule in `inapplicable` has `nodes: []` and `impact: null`. A rule is inapplicable when no
  candidate node survived its selector, `matches` filter, hidden-element filter and context, or
  when the rule has no checks.
- `error` appears only on `incomplete` entries produced by an exception (below).

## NodeResult

v1: `{ any, all, none, impact, html, target, failureSummary }`; v2 and `no-passes`: the same
without `failureSummary`. `failureSummary` is present only on nodes in `violations` and
`incomplete`. Option-dependent keys are inserted as
`any, all, none, impact, html, element?, target?, ancestry?, xpath?, failureSummary?`.

| Key | Value |
|---|---|
| `any`, `all`, `none` | arrays of CheckResult, filtered by outcome (`results-semantics.md`) |
| `impact` | `null` for passing nodes; otherwise the highest impact among the listed checks; `null` when none of them has an impact |
| `html` | `axe.utils.getElementSource(element)` (truncated opening tag for large elements); `null` with `configure({ noHtml: true })` |
| `target` | array, one entry per frame level (top window first); each entry a selector string, or an array of strings when the element is inside shadow DOM (`results-selectors.md`) |
| `ancestry` | same structure as `target`, full `:nth-child` paths |
| `xpath` | array of XPath strings, one per frame level |
| `element` | the DOM element (with `elementRef`) |
| `failureSummary` | multi-line remediation text (`results-semantics.md`) |

## CheckResult

```
{ id, data, relatedNodes: [RelatedNode], impact, message }
```

- `id`: check id (may equal a rule id, e.g. `color-contrast`, `region`).
- `data`: whatever the check recorded (any JSON value), or `null` when nothing was recorded.
  Examples (**obs**): `color-contrast` failure → `{ fgColor: '#777777', bgColor: '#ffffff',
  contrastRatio: 4.47, fontSize: '12.0pt (16px)', fontWeight: 'normal', messageKey: null,
  expectedContrastRatio: '4.5:1' }`; `non-empty-title` with no title → `{ messageKey: 'noAttr' }`;
  `region` → `{ isIframe: false }`.
- `impact`: the rule's configured impact when the rule has one; otherwise the check's own
  metadata impact; the key is **absent** when neither exists (**obs**). For every built-in rule
  the check impact therefore equals the rule's documented impact (`rules-metadata.md`).
- `message`: the check's pass, fail or incomplete message for this outcome, rendered from its
  template with `data`. A missing incomplete message falls back to a generic "could not tell"
  sentence (the default locale's text).
- `relatedNodes`: other elements relevant to the finding, each `{ html, target }` (plus
  `element`, `ancestry`, `xpath` with the options; only `html` with `selectors: false`). Related
  nodes inside frames have frame-prefixed targets like nodes do.

## `error` on incomplete rules

When a rule's `matches` function or one of its checks throws, the rule is reported in
`incomplete` with a single node — the element being processed when it failed — whose
`any`/`all`/`none` are empty, and the rule gains (**obs**):

```
error: { message, stack, name, ruleId, method, cause?, errorNode? }
```

- `name`: the thrown error's `name` (`'TypeError'`, `'Error'`, …).
- `message`: `<thrown message> Skipping <ruleId> rule.` (**obs** `kaboom Skipping r-throw rule.`).
- `method`: `<checkId>#evaluate` for a failing check, `#matches` for a failing rule filter.
- `ruleId`: the rule id. `stack`: the original stack. `cause`: serialised cause if any.

Other results of the run are unaffected. Lighthouse reads `name` and `message` from this field.

## `frame-tested`

Not a property but a rule worth noting: frames that could not be tested produce an `incomplete`
`frame-tested` node targeting the frame element, impact `critical`, with the `frame-tested` check
in `all` (**obs**). Tested frames produce passing `frame-tested` nodes.

## Raw, rawEnv and partial shapes

See `api-reporters.md` (raw, rawEnv) and `api-frames.md` (`runPartial` output).

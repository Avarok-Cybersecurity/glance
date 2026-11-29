# API: `axe.configure`, `axe.reset`, `axe.resetLocale`

`configure(spec)` changes the engine's configuration in the **current window only**. It does not
propagate into frames; integrations must call it with the same argument in every frame.
Returns `undefined`. Calls accumulate: each call merges into the current configuration.

## The `spec` object

| Field | Type | Meaning |
|---|---|---|
| `branding` | string, or deprecated `{ brand?, application? }` | sets the help-URL application key; the object form can also change the brand path segment |
| `reporter` | reporter name or reporter function | the default reporter for later runs |
| `checks` | array of check objects | add new checks or override fields of existing ones |
| `rules` | array of rule objects | add new rules or override fields of existing ones |
| `standards` | object | patch the standards tables (`ariaAttrs`, `ariaRoles`, `htmlElms`, `cssColors`) |
| `locale` | object | replace rule and check strings at runtime |
| `disableOtherRules` | boolean | disable every rule not named in this call's `rules` |
| `axeVersion` | string | declare the axe version a custom ruleset was written for |
| `ver` | string | deprecated alias of `axeVersion` |
| `noHtml` | boolean | when `true`, every `html` field in results is `null` |
| `allowedOrigins` | string[] | origins this window will exchange frame messages with |

### `configure()` argument errors (obs)

| Call | Result |
|---|---|
| `configure()` | throws `TypeError` (property read on `undefined`; message is the engine's own) |
| `configure('x')` | no error, no effect |
| `configure({ reporter: 'nope' })` | no error; later runs use the default reporter's output |
| `configure({ branding: 5 })` | no error, no visible effect |
| `configure({ standards: { nope: {} } })` | no error, no effect |

## `branding` and `helpUrl` (obs)

`helpUrl` has the form `https://dequeuniversity.com/rules/<brand>/<major.minor>/<ruleId>?application=<app>`
with defaults `brand = axe`, `app = axeAPI`, version `4.14`.

| Configure call (applied in order on one page) | `helpUrl` of `image-alt` |
|---|---|
| none | `https://dequeuniversity.com/rules/axe/4.14/image-alt?application=axeAPI` |
| `{ branding: 'myapp' }` | `…/rules/axe/4.14/image-alt?application=myapp` |
| `{ branding: { brand: 'acme', application: 'tool' } }` | `…/rules/acme/4.14/image-alt?application=tool` |
| then `{ branding: { brand: 'onlybrand' } }` | `…/rules/onlybrand/4.14/image-alt?application=tool` (application kept) |
| then `reset()` | back to the default |

A rule whose metadata supplies its own `helpUrl` keeps that URL unchanged (**obs** custom rule
with `helpUrl: 'https://example.com/x'`). A custom rule without one gets the Deque URL pattern
built from its id.

## `checks` entries

Each entry must be an object with an `id`; otherwise `configure` throws:

> `TypeError`: `Configured check {"evaluate":"x"} is invalid. Checks must be an object with at least an id property`

(the JSON of the offending entry is embedded). Fields: `id` (required), `evaluate` (a function, or
the string id of a built-in evaluate function), `after` (function or id), `options` (any),
`matches` (string), `enabled` (boolean, default `true`), `metadata: { impact?, messages? }`.

- An existing `id` overrides only the fields supplied. Overriding `options` changes the option
  object later evaluations receive (**obs**).
- `enabled: false` removes that check's result from every rule that lists it (**obs** disabling
  `has-alt` drops it from `image-alt` node check lists).
- A string `evaluate`/`after`/`matches` that is not a known function id throws
  `ReferenceError`: `Function ID does not exist in the metadata-function-map: <id>`.
- A new check without `evaluate` is accepted by `configure` (**obs**).

Check `evaluate(node, options, virtualNode)` runs with `this` providing `data(value)`,
`relatedNodes(elements)` and `async()` (returns a `done(result)` callback for asynchronous
checks). It returns `true` (pass), `false` (fail) or `undefined` (cannot tell). All three helpers
work as described (**obs** a check calling `this.data({v:1})` and `this.relatedNodes([parent])`
produced `data: {"v":1}` and one related node; an `async()` check resolving after 10 ms was
honoured).

`after(results, options)` receives the check results for every node of the rule (from all
frames) and returns the subset to keep (**obs** `after` returning `results.slice(0,1)` left one
passing node).

## `rules` entries

Each entry must have an `id`, else:

> `TypeError`: `Configured rule {"selector":"p"} is invalid. Rules must be an object with at least an id property`

Fields: `id`, `selector` (default `*`), `excludeHidden` (default `true`), `enabled` (default
`true`), `pageLevel` (default `false`), `any`/`all`/`none` (arrays of check ids, or
`{ id, options }`), `tags` (default `[]`), `matches` (function or id), `impact`, `reviewOnFail`
(default `false`), `actIds`, `metadata: { description, help, helpUrl }`.

- Overriding an existing rule replaces only the given fields (**obs**: `{ id: 'image-alt',
  impact: 'minor', tags: ['x-tag'] }` makes the rule, its nodes and its checks report `minor`, and
  `getRules(['x-tag'])` finds it).
- A rule listing an unknown check id is accepted; at run time it lands in `incomplete` with an
  `error` (**obs**).
- A rule with no checks at all is always `inapplicable` (**obs**).
- `disableOtherRules: true` leaves enabled only the rules in that same call (**obs**:
  `{ rules: [{ id: 'image-alt', enabled: true }], disableOtherRules: true }` → `getRules()` reports
  only `image-alt` enabled; a bare `run()` runs only `image-alt`).

## `axeVersion` / `ver` (obs, current version 4.14.1)

| Value | Result |
|---|---|
| `4.0.0`, `4.14.0`, `4.14.1` | accepted |
| `4.14.2`, `4.15.0`, `5.0.0`, `4.14.1-canary.1` | throws `Error` `Configured version <v> is not compatible with current axe version 4.14.1` |
| `banana` | throws `Error` `Invalid configured version banana` |
| `ver: '5.0.0'` | same incompatibility error as `axeVersion` |

Rule: compatible iff same major and the configured version is not newer than the current one;
a pre-release of the current version counts as not compatible.

## `allowedOrigins` (obs)

- must be an array, else `TypeError` `Allowed origins property must be an array`;
- the entry `'*'` throws `Error` `"*" is not allowed. Use "<unsafe_all_origins>" instead`;
- `'<same_origin>'` stands for this window's origin; `'<unsafe_all_origins>'` allows all;
  `[]` blocks all frame communication. Default: same origin only. Effects in `api-frames.md`.

## `locale`

Shape: `{ lang?, rules?: { [ruleId]: { description?, help? } }, checks?: { [checkId]: { pass?,
fail?, incomplete? } }, failureSummaries?: {...} }`. Strings use the message template syntax
(`${data}`, `${data.prop}`, `singular`/`plural`, `messageKey` maps), described in
`results-semantics.md`.

- unknown rule id → `Error` `Locale provided for unknown rule: "<id>"`;
- unknown check id → `Error` `Locale provided for unknown check: "<id>"`;
- unknown keys inside a known rule entry are ignored (no error).
- Applying a locale changes `help`/`description` in results and in `getRules()`, and check
  messages (**obs**). Untranslated messages keep the default text.

## `standards`

Patches are deep-merged into the tables; `axe.utils.getStandards()` reflects the patch until
`reset()` (**obs**). See `concepts-roles.md` for what the tables mean.

## `noHtml`

With `noHtml: true`, node `html` and every related node's `html` are `null` (not omitted)
(**obs**).

## `axe.reset()`

Restores the default configuration: branding, default reporter (`v1`), rule and check overrides
(enabled flags, impacts, tags, options), standards, locale, `allowedOrigins`. Observed in 4.14.1:

- rules and checks **added** by `configure` are removed too (**obs**: after `reset()`, custom rule
  ids no longer appear in `getRules()`). The public docs say the opposite; follow the observed
  behaviour.
- reporters added with `addReporter` stay registered, but the default goes back to `v1`.
- a custom frame messenger is replaced (see `api-frames.md`).

## `axe.resetLocale()`

Restores only the strings that were active before the first `configure({ locale })`; no-op if no
locale was ever applied; safe to call repeatedly (**obs** help text back to its default length).

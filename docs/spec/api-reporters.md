# API: `getRules`, reporters, `version`, `source`, plugins

## `axe.getRules(tags?)`

Returns an array with one entry per registered rule, in registry order (the order of the table in
`rules-metadata.md`; rules added by `configure` follow the built-ins in the order added).

Entry fields, in this key order (**obs**):

| Key | Value |
|---|---|
| `ruleId` | rule id |
| `description` | rule description string (localisable) — omitted when the rule has none |
| `help` | rule help string (localisable) — omitted when the rule has none |
| `helpUrl` | see `api-configure.md` § branding |
| `tags` | the rule's tags array (`[]` when none) |
| `actIds` | present only when the rule maps to W3C ACT rules: array of ACT rule ids |
| `enabled` | `true` when the rule runs in a default `run()` |

Filtering (**obs**):
- `tags` omitted, `undefined` or `[]` → all 105 rules;
- otherwise a rule is returned when it has **at least one** of the given tags (OR);
- tag matching is exact and case-sensitive (`['WCAG2A']` → `[]`); unknown tags → `[]`;
- `getRules` does not exclude disabled, experimental or deprecated rules.

`getRules(['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa'])` returns 70 rules (the MVP set,
listed in `00-index.md`).

## Reporters

A reporter turns raw rule results into the value `run` resolves with.

Signature: `reporter(rawResults, options, resolve, reject)`.
- `rawResults`: the `raw` format below.
- `options`: the normalised run options plus `reporter` (**obs** keys for `run({ runOnly, xpath,
  reporter })`: `runOnly`, `reporter`, `xpath`). When called from `finishRun`, `options` also
  carries `environmentData` (the environment of the top window, see `results-shape.md`).
- Call `resolve(value)` once; `run` resolves with `value`. `reject(err)` or a synchronous throw
  rejects `run` with that error (**obs**).

Built-in names: `v1`, `v2`, `raw`, `rawEnv`, `no-passes` (`hasReporter` is `true` for exactly
these; `raw-env` from the older docs is **not** registered, **obs**).

| Reporter | Output |
|---|---|
| `v1` (default) | results object; nodes in `violations` and `incomplete` carry `failureSummary` |
| `v2` | results object without `failureSummary` |
| `no-passes` | results object with only `violations` (no `passes`, `incomplete`, `inapplicable` keys) and no `failureSummary`; nodes use the v2 shape |
| `raw` | the raw array (below) |
| `rawEnv` | `{ raw: <raw array>, env: { testEngine, testRunner, testEnvironment, timestamp, url } }` |

Unknown reporter name (via `run` options or `configure`): the `v1` output is produced and
`toolOptions.reporter` keeps the given name (**obs**).

### Raw format

An array with one element per rule that ran (page-level rules omitted when not applicable), each:

```
{ id, result, pageLevel, impact, tags, description, help, helpUrl,
  inapplicable: [], passes: [NodeRaw], incomplete: [NodeRaw], violations: [NodeRaw] }
```

`result` ∈ `'passed' | 'failed' | 'cantTell' | 'inapplicable'`. `NodeRaw` is
`{ any, all, none, impact, result, node }` where `result` is `'passed' | 'failed' | 'cantTell'`,
check entries are `{ id, data, impact, message, relatedNodes }` and `node` is a serialised element:

```
{ selector: [...], source: '<html string>', xpath: [...], ancestry: [...],
  nodeIndexes: [n, ...], fromFrame: boolean }
```

`selector`, `xpath`, `ancestry` are always present in raw output (one entry per frame level, see
`results-selectors.md`); `nodeIndexes` holds, per frame level, the node's index in that frame's
flattened tree in document order, counting element **and text** nodes (`html` = 0; **obs**: in
`<html><head><title>t</title></head><body>\n<main><h1>x</h1><img>` the `img` has index 9). With `elementRef: true` the raw node additionally has `element`.
In raw output the check lists for a node are already filtered as described in
`results-semantics.md`.

### `axe.addReporter(name, fn, isDefault?)`

Registers `fn` under `name` (replacing any reporter of that name). With `isDefault === true` it
also becomes the default reporter (**obs**: a reporter resolving `'I am default'` registered as
default made a bare `run()` resolve with that string). Returns `undefined`.

### `axe.hasReporter(name)` → boolean.

### `axe.getReporter(name)`

Returns the registered reporter function for `name`. For an unknown name it returns the default
reporter function (`v1` unless changed) rather than `undefined` (**obs**: `typeof` is
`'function'`).

### Interaction with `configure` and `reset`

- `configure({ reporter: 'v2' })` sets the default; `run({ reporter })` overrides it per run and
  `toolOptions.reporter` reports the one used (**obs**).
- `configure({ reporter: fn })` installs `fn` as the default reporter (**obs**).
- `reset()` restores `v1` as the default but keeps reporters registered by `addReporter`
  (**obs**).

## `axe.version`

The string `'4.14.1'`. Also reported as `results.testEngine.version`.

## `axe.source`

When the package is loaded in Node (`require('axe-core')`), the exported object exposes `source`:
the complete browser script as one string. Evaluating that string in a page (or frame) defines a
global `axe` with the API in these chapters. In the browser build, `source` itself is not needed.

How integrations use it (from their public docs and Apache-2.0 sources, not from axe-core):

- **@axe-core/playwright** (README): `new AxeBuilder({ page }).analyze()` injects the source into
  every frame of the page itself, maps `include`/`exclude`/`withRules`/`withTags`/`disableRules`/
  `options` onto the context and options arguments, and by default runs `runPartial` in each frame
  and `finishRun` in a separate blank page. Its `setLegacyMode()` instead calls `run` in the top
  frame and relies on frame messaging, with cross-origin frames reported by `frame-tested`.
- **Lighthouse** (accessibility gatherer, Apache-2.0): evaluates the bundled source in the page,
  then calls `configure({ branding: { application: 'lighthouse-<random>' }, noHtml: true })`
  and `run(document, { elementRef: true, runOnly: { type: 'tag', values: ['wcag2a','wcag2aa'] },
  resultTypes: ['violations','inapplicable'], rules: { …per-rule enabled overrides… } })`. It reads
  `violations`, `incomplete` (including each rule's `error`), `inapplicable`, `passes` ids,
  `testEngine.version`, node `target`, `failureSummary`, `element` and `relatedNodes[].element`.

A replacement must therefore (a) be loadable by evaluating one string, (b) define `window.axe`
synchronously, and (c) work when injected into many frames independently.

## Plugins

### `axe.registerPlugin(plugin)`

`plugin = { id, run(...args), commands: [{ id, callback(data, callback) }], cleanup?(done) }`.
After registration `axe.plugins[id]` is an object with `run`, `collect`, `add` and a registry of
instances (**obs** keys `_run`, `_collect`, `_registry`; `add` is callable). `commands` are
registered so other frames can reach them through frame messaging. Registering the same id twice
does not throw (**obs**). A plugin object without `commands` throws a `TypeError` (property read
on `undefined`, **obs**).

`axe.plugins[id].add(instance)` stores `instance` under `instance.id`. Inside the plugin's `run`,
`this._registry[instanceId][action]` is that instance's method (**obs**: `run('inst','go',opts,cb)`
reached the instance's `go(opts, done)`; `done('result')` delivered `'result'` to `cb`).

### `axe.cleanup(resolve?, reject?)`

Calls the `cleanup(done)` of every registered plugin instance, in this frame and in child frames
(via frame messaging), then calls `resolve()`; on failure calls `reject(reason)` (**obs** resolve
called after the instance's cleanup ran). Calling it with no arguments does not throw.

### `axe.plugins`

`{}` until a plugin is registered (**obs**).

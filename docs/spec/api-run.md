# API: `axe.run`

Clean-room behavioural specification for axe-core 4.14.1 compatibility. Every behaviour here
was taken from the public API documentation, the TypeScript declarations, or observed by running
the published package as a black box (Chromium headless shell 159, Playwright 1.65.1). Observed
pairs are marked **obs**; the probe scripts are listed in `SOURCES-A.md`.

## Signatures

```
run(context?)                          -> Promise<Results>
run(options)                           -> Promise<Results>
run(callback)                          -> undefined
run(context, callback)                 -> undefined
run(options, callback)                 -> undefined
run(context, options)                  -> Promise<Results>
run(context, options, callback)        -> undefined
```

`Results` is whatever the selected reporter produces (see `results-shape.md`). With the default
reporter (`v1`) it is the results object.

## Argument disambiguation

Arguments are examined left to right.

1. If the first argument is a function, it is the callback; context and options are defaulted.
2. Otherwise the first argument is a **context** when it is any of: a DOM `Node` (element or
   `document`), a `NodeList`, a string, an array, or a plain object that has at least one of the
   keys `include`, `exclude`, `fromFrames`, `fromShadowDom`. Anything else (a plain object without
   those keys) is taken as the **options** object, and the context becomes `document`.
3. When the first argument was a context, the second argument (if not a function) is options and
   the third is the callback.

Consequences (**obs**):

| Call | Effect |
|---|---|
| `run({})` | `{}` is options; whole document; all enabled rules |
| `run({ foo: 1 })` | unknown option keys are accepted and echoed into `toolOptions` |
| `run({ include: '#a', runOnly: ['image-alt'] })` | the object is a context; `runOnly` is ignored |
| `run({}, { runOnly: ['image-alt'] })` | rejects: `TypeError` "axe.run arguments are invalid" |
| `run(null, {...})`, `run(5)` | rejects: `TypeError` "axe.run arguments are invalid" |
| `run(undefined, {...})` | context defaults to `document` |

A second-position `{}` (an object with none of the context keys used where a context is expected)
is invalid; in first position the same object is options.

## Return value and callback

- Without a callback, `run` returns a Promise that resolves with the reporter output or rejects
  with an `Error`.
- With a callback, `run` returns `undefined`. The callback is called as `callback(null, results)`
  on success and `callback(error)` (second argument `undefined`) on failure.
- Context-validation failures are delivered to the callback **synchronously**, before `run`
  returns (**obs**: a callback that reads a variable assigned from `run`'s return value sees it
  uninitialised). With the promise form these failures are still a rejected promise.
- The API docs state the callback receives "null or an Error"; when there is no error the first
  argument is exactly `null` (**obs**).

## Concurrency

Only one `run` (or `runPartial`) may be in flight per window. Starting a second one before the
first settles rejects the second with:

> `Axe is already running. Use \`await axe.run()\` to wait for the previous run to finish before starting a new run.`

(exact string, backticks included; **obs** with two `run` calls started in the same tick). The
first run completes normally.

## Lifecycle around a run

1. Validate options (`options-run.md`) and context (`options-context.md`). Errors reject.
2. Build the flattened tree for the context root (`concepts-tree.md`). If `axe.setup()` was called
   beforehand and its tree still exists, the run works against it (**obs**: `setup()` then `run()`
   succeeds).
3. If `iframes` is not `false`, ask every in-context frame to run (via the frame messenger,
   `api-frames.md`) and wait for results.
4. Preload assets needed by enabled rules (`preload` option).
5. Run rules: each rule selects candidate nodes, filters them, evaluates checks, and aggregates
   outcomes (`results-semantics.md`).
6. Run each check's `after` step (page-level post-processing) in the initiating window.
7. Hand raw results to the reporter; resolve with its output.
8. Tear down the tree and caches (equivalent to `axe.teardown()`). After a run, accessing
   `commons` functions that need the tree throws (they need a fresh `setup()`).

## Errors raised by `run` (exact messages, all **obs**)

| Input | Error type | Message |
|---|---|---|
| selector or node list that matches nothing in the page | `Error` | `No elements found for include in page Context` |
| detached element (`document.createElement('div')`) | `Error` | same as above |
| a `fromFrames` include whose final selector matches nothing in the frame | `Error` | `No elements found for include in frame Context` |
| a `fromFrames` include whose frame selector matches no frame | `Error` | `No elements found for include in page Context` |
| invalid CSS selector string | browser `DOMException` (`SyntaxError`) | the browser's own `querySelectorAll` message, e.g. `Failed to execute 'querySelectorAll' on 'Document': '##bad' is not a valid selector.` |
| `fromFrames` on the same object as `include`/`exclude` | `Error` | `Invalid context; fromFrames must be used inside include or exclude. It should not be on the same object.` followed by a newline and `See: https://github.com/dequelabs/axe-core/blob/master/doc/context.md` |
| `fromShadowDom` array containing a `fromFrames` object | `Error` | `Invalid context; shadow selector must be inside fromFrame instead` + newline + the same `See:` line |
| `runOnly` errors, `rules` errors | `Error` | see `options-run.md` |
| frame never answered within `frameWaitTime` | `Error` | `Axe in frame timed out: <frame selector>` (e.g. `Axe in frame timed out: #cross`) |
| a second concurrent run | `Error` | see Concurrency |
| `externalAPIs` internals promise did not settle within its timeout | `Error` | `Timeout called for elementInternals` |
| `externalAPIs` internals promise rejected | the rejection's error | its own message |
| reporter rejected / threw | that error | its own message (**obs** `reject(new Error('boom'))` → rejects with `boom`) |

A run never rejects because a single rule or check threw; that becomes an `incomplete` result
carrying an `error` (see `results-semantics.md`).

## Page-level vs partial context

A rule declared page-level runs only when the context is the whole page: the include set is the
document (explicitly, by default, or by an empty include list) — excludes are allowed. In 4.14.1
the only built-in page-level rule is `bypass` (**obs** raw reporter `pageLevel: true` only for it).
When the context is not the whole page, a page-level rule is **omitted from every result group**
(it is neither inapplicable nor anything else; **obs**: `run('#a')` returns 89 of the 90 default
rules, missing `bypass`).

Rules that inspect the document root (for example `document-title`, `html-has-lang`, `region`,
`frame-tested`) are ordinary rules whose selector targets `html`/the document; with a narrower
include they simply match nothing and are reported in `inapplicable` (**obs**).

## Example (obs)

Input page: `<main><h1>x</h1><img id="i1" src="a.png"><img src="b.png" alt="ok"></main>`.

```
await axe.run({ runOnly: ['image-alt'] })
→ violations[0].id = 'image-alt', nodes[0].target = ['#i1'], nodes[0].impact = 'critical'
→ passes[0].nodes[0].target = ['img[src="b.png"]'], impact null
```

## Unknown reporter

`run({ reporter: 'nope' })` does not fail: the default reporter's output is produced and
`toolOptions.reporter` is `'nope'` (**obs**). See `api-reporters.md`.

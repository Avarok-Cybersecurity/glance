# API: frames — `runPartial`/`finishRun`, `frameMessenger`, origins, `externalAPIs`

Two ways to test pages with frames:

1. **Messaging mode**: `axe.run` in the top window asks each in-context frame (that has the engine
   loaded) to run, over a frame messenger (default: `window.postMessage`), and merges the answers.
2. **Partial mode**: the integrator calls `axe.runPartial` in every frame itself and passes the
   collected pieces to `axe.finishRun`. No frame-to-frame messaging is used.

## Messaging mode behaviour (obs)

Setup for all rows: a top page with an image lacking `alt`, a same-origin iframe `#same` (which
itself contains `#gc`), a cross-origin iframe `#cross`, and a same-origin iframe `#bare` with no
engine loaded. Rules `image-alt` and `frame-tested`.

| Configuration | `image-alt` violations | `frame-tested` incomplete | wall time |
|---|---|---|---|
| default | `['#ti']`, `['#same','#ci']`, `['#same','#gc','#gi']` | `#cross`, `#bare` | ≈ 500 ms |
| `iframes: false` | `['#ti']` only | `#same`, `#cross`, `#bare` | ≈ 1 ms |
| `allowedOrigins: ['<same_origin>', <cross origin>]` in every frame | adds `['#cross','#ci']`, `['#cross','#gc','#gi']` | `#bare` | ≈ 500 ms |
| `allowedOrigins: ['<unsafe_all_origins>']` | same as previous row | `#bare` | ≈ 500 ms |
| `allowedOrigins: []` in every frame | `['#ti']` only | all three frames | ≈ 500 ms |
| `pingWaitTime: 0, frameWaitTime: 1500` (default origins) | — | — | **rejects** `Axe in frame timed out: #cross` |

Rules:
- Before asking a frame to run, the parent pings it and waits up to `pingWaitTime` ms (default
  500) for a reply. A frame that does not answer the ping (no engine, wrong origin, blocked) is
  skipped and reported by `frame-tested` as `incomplete` (impact `critical`, the check listed in
  `all`). The ~500 ms wall time above is that wait.
- With `pingWaitTime: 0` the ping is skipped; a frame that then never answers the run request makes
  the whole `run` reject after `frameWaitTime` ms (default 60000) with
  `Axe in frame timed out: <frame selector>`.
- Frames answer only to origins they allow, and send only to origins they allow; the check is made
  in each frame with that frame's own `allowedOrigins`.
- Frame results are merged into the parent's: node `target` arrays get the frame element's selector
  prepended; nodes are ordered as if the frame's content stood at the frame element's position.
- Frames that were tested pass `frame-tested`.

## `axe.frameMessenger({ open, post })`

Replaces the transport. Must be installed in **every** frame.

- `open(topicHandler)` is called once at installation; it sets up listening and may return a
  `close` function, which is called when another messenger is installed. `topicHandler(data,
  responder)` must be called for every incoming topic message.
- `post(frameWindow, data, replyHandler)` sends `data` to a child window. `data` has the keys
  `topic`, `message`, `channelId`, `keepalive` (**obs**). Replies are delivered by calling
  `replyHandler(message, keepalive, responder)`; `message` may be an `Error`, which must be
  propagated as an `Error`. Returning `false` tells the engine nothing was sent.
- `responder(message, keepalive?, replyHandler?)` is how the receiving side answers.
- Observed topics a child receives during one `run`: `axe.ping`, then `axe.start` (**obs**).
- Validation: a messenger object without a function `open` throws `Error` `open callback must be
  a function` (**obs**, also for `{}`).
- Messages are JSON-serialisable; the engine never relies on structured cloning of DOM objects.

Observed with a custom messenger that relays over `postMessage`: frame content was tested exactly
as with the default (**obs** targets `['#a']`, `['#fr','#fi']`). With a messenger whose `post`
returns `false`, the frame was reported by `frame-tested` and the run still took ≈ 500 ms
(**obs**; the docs suggest the ping wait should be skipped — treat the wait as not guaranteed).
After `reset()` following a custom messenger in both frames, frame content was no longer
collected in our probe (**obs**, only `['#a']`); an implementation may restore the default
messenger on `reset`, but this exact sequence is not a compatibility requirement.

## `axe.runPartial(context?, options?)` → `Promise<PartialResult>`

Runs the current window only, never contacting frames. Accepts the same context and options as
`run`; a third callback argument is ignored (the promise still resolves; **obs**). Calling it with
no arguments tests the whole document.

`PartialResult` (**obs** key order): `{ results, frames, environmentData }`.
- `results`: one entry per rule: `{ id, result: 'inapplicable', pageLevel, impact: null, nodes }`.
  At this stage `result` is always `'inapplicable'` and `impact` `null`; each node is
  `{ any, all, none, node }`. Check entries here are `{ id, data, result, relatedNodes }` with
  `result` ∈ `true|false|undefined` and **no** `message`/`impact`; the lists are unfiltered (every
  check the rule ran on that node). `node` is a serialised element (raw reporter shape).
- `frames`: serialised elements for each in-context frame of this window, in document order.
- `environmentData`: `{ testEngine, testRunner, testEnvironment, timestamp, url }` of this window.
- Element references are never included, even with `elementRef` (docs).

## `axe.finishRun(partialResults, options?)` → `Promise<Results>`

Combines partial results and runs `after` steps and the reporter. Requirements:

- `partialResults[0]` is the top window's result. The array is in **depth-first pre-order**:
  each frame's result comes before its first child frame's, and a frame's whole subtree comes
  before its next sibling (docs: `[top, frame_1, frame_1a, frame_2]`).
- A frame that could not be run is represented by `null`, and its descendants are omitted.
  Such frames appear in `frame-tested` as `incomplete` (**obs** `[top, null, …]` marked `#same`).
- The top result's `environmentData` supplies `url`, `timestamp`, `testEnvironment` etc.
- `finishRun` does not touch the DOM; it may run in a different page (integrations run it in a
  blank page).

Errors (**obs**): `finishRun({})` throws `TypeError` (`partialResults.find is not a function`);
`finishRun([])` resolves with empty groups; `finishRun([null])` throws `TypeError` (reading
`environmentData` of `null`). An implementation should reject in these cases; matching the exact
message is not required.

With `elementRef: true`, `finishRun` nodes contain an `element` key (value not an element)
(**obs**).

## `axe.utils.getFrameContexts(context?, options?)` → `FrameContext[]`

Lists the frames inside `context` that must be tested, each `{ frameSelector, frameContext }`:

- `frameSelector`: the frame element's ancestry selector (full path with `:nth-child`, see
  `results-selectors.md`), as a string, or an array of strings when the frame is in shadow DOM.
- `frameContext`: `{ include, exclude, initiator: false, focusable, size: { width, height },
  page }` where `include`/`exclude` are the parts of the context that apply inside that frame
  (unlabelled frame-selector arrays), `focusable` says whether the frame element can take focus,
  `size` is the frame element's box, and `page` is `true` when the frame is tested as a whole page.
- Returns `[]` when `options.iframes === false`.

Example (**obs**, page with three iframes in `main`):

```
getFrameContexts()  → [{ frameSelector: 'html > body > main > iframe:nth-child(2)',
                          frameContext: { include: [], exclude: [], initiator: false,
                                          focusable: true, size: { width: 304, height: 154 },
                                          page: true } }, … two more ]
getFrameContexts({ include: [{ fromFrames: ['#same', 'main'] }], exclude: ['#ti'] })
                    → [{ frameSelector: 'html > body > main > iframe:nth-child(2)',
                          frameContext: { include: [['main']], exclude: [], …, page: false } }]
```

Calling `getFrameContexts` builds the flattened tree; call `runPartial` right after it in the same
frame so the tree is reused (docs).

## `axe.externalAPIs({ getElementInternals?, elementInternalsTimeout? })`

Supplies data the engine cannot gather itself (for example from an isolated extension world).
(The key is `getElementInternals`, as in the type declarations; the prose docs' `elementInternals`
key is ignored, **obs**.) `getElementInternals()` returns a promise of
`[{ ancestry, internals: { role?: string, <idref prop>: { type: 'HTMLElement', value: selector },
<idrefs prop>: { type: 'NodeList', value: [selector] } } }]`. The docs say only `internals.role`
is used, but 4.14.1 also uses ARIA properties: `ariaExpanded` and `ariaChecked` supplied this way
change `aria-valid-attr-value` and `aria-required-attr`, and the data applies even to elements
never defined as custom elements (**obs**, `integration-fixtures.md` §6). When set, the engine uses only this data. `elementInternalsTimeout` (ms, default
1000) bounds the wait; on timeout `run` rejects with `Timeout called for elementInternals`; if the
promise rejects, `run` rejects with that error (**obs**). `externalAPIs({})` clears both.

Without `externalAPIs`, custom elements expose internals to the engine by the community protocol:
a global `WeakMap` `globalThis._elementInternals` keyed by element, or a property `_internals`,
`internals`, `internals_`, or symbol `Symbol('internals')` / `Symbol('privateInternals')` on the
element (docs), or a symbol made with `Symbol.for('internals')` (**obs**); internals kept only in
a private field are not found (**obs**). The internals' `role` then acts as the element's implicit
role, and its ARIA properties (`ariaChecked`, `ariaExpanded`, `ariaLevel`, …) act like the
matching attributes where an attribute is absent (**obs**; per-rule table in
`integration-fixtures.md` §6). On by default since 4.13.0 (changelog #5284).

# API: `setup`/`teardown`, public `axe.utils`, documented `axe.commons`

Only members named in the type declarations or the public docs are in scope. The live `axe`
object carries many more properties (underscore-prefixed state, undocumented helpers); they are
not part of the public API (backwards-compatibility doc) and need not exist in a replacement,
**except** `axe._tree`, which the docs tell rule authors to pass to `utils.querySelectorAll`.

## `axe.setup(node?)` → root virtual node

Builds the flattened tree (`concepts-tree.md`) rooted at `node` (default
`document.documentElement`) and the caches the `commons` functions need, then returns the root
virtual node. `axe._tree` becomes an array whose first element is that root.

- `setup()` while a tree exists throws `Error`:
  `Axe is already setup. Call \`axe.teardown()\` before calling \`axe.setup\` again.` (**obs**)
- `setup(document.querySelector('main'))` returns a node with `props.nodeName === 'main'`.
- A `run` started after `setup()` uses the existing tree and succeeds (**obs**); the run tears it
  down at the end.
- Virtual node shape (public part, docs and `.d.ts`): `actualNode`, `children`, `parent`,
  `shadowId` (identifies the shadow root the node is in, `undefined` in the light DOM),
  `attr(name)` → string|null, `hasAttr(name)` → boolean, `props` (`nodeName` lower-case,
  `nodeType`, `id`, `nodeValue`, and more), `boundingClientRect`.

## `axe.teardown()`

Discards the tree and caches. Safe to call repeatedly, including with no tree (**obs**). After it,
`commons` functions that need the tree fail (for example `commons.text.accessibleText(el)` throws
a `TypeError`, and `commons.aria.implicitRole(el)` throws
`Cannot get implicit role of a node outside the current scope.`, **obs**).

## `axe.utils` members

| Member | Behaviour (all **obs** unless marked docs) |
|---|---|
| `getElementSource(node, { maxLength?, attrLimit? })` | opening tag(s) as HTML. For an element: its `outerHTML` when short; long elements are cut to the opening tag and long attribute lists truncated, ending in ` ...>` (a 269-char result for a 20-attribute `div` ended `data-t="20" ...>`; with `maxLength: 60` → `<div id="long" class="cccccccccc" data-a="1" data-b="2" ...>`). Text node → its text. `null` → `''`. This is the function that produces node `html` in results. Observed: past `outerHTML` (kept when ≤ `maxLength`, 300) the tag is written from the attributes with raw values (`&`, `"`, `<`, no-break space unescaped); values over `attrLimit` (20) are cut to it plus `...` only when the full tag exceeds `maxLength`; attributes are then added while the tag plus ` ...>` fits, ending `>` when all fit and ` ...>` otherwise (a full tag of 297-300 characters drops its last attribute). |
| `getFrameContexts(context?, options?)` | see `api-frames.md`; invalid selector → browser `DOMException` |
| `shadowSelect(sel)` | first element matching a cross-tree selector (string, or array: host selectors then the final selector); `null` when none; non-string/array → browser `DOMException` (`'5' is not a valid selector`) |
| `shadowSelectAll(sel)` | all matches, as an array (`['my-h','p']` → 1) |
| `getStandards()` | deep copy of the standards tables: keys `ariaAttrs`, `ariaRoles`, `htmlElms`, `cssColors` |
| `isContextSpec(x)` | `true` for a node, string, array, or object with a context key; `false` for `{}` and for options objects (`[document,{runOnly:[]},{exclude:'a'},'a',{},[]]` → `[true,false,true,true,false,true]`) |
| `isContextObject(x)` | `true` only for an object with `include` or `exclude` (`{fromFrames:[…]}` → `false`) |
| `isContextProp(x)` | `true` for a selector, labelled selector object, or node; `false` for `{include}` objects |
| `isLabelledFramesSelector(x)` | `true` when `x` has a `fromFrames` property (array or not) |
| `isLabelledShadowDomSelector(x)` | `true` when `x` has a `fromShadowDom` property (any length) |
| `normalizeRunOptions(opts)` | returns options with `runOnly` in object form: `{runOnly:'wcag2a'}` → `{runOnly:{type:'tag',values:['wcag2a']}}`; `{runOnly:['image-alt']}` → `{type:'rule',…}`; `{}` → `{}`; throws the same errors as `run` (`options-run.md`) |
| `uuid(opts?, buf?, offset?)` | RFC 4122 version-4 UUID string (36 chars). With `{ random: 16 bytes }` the bytes are used, setting the version nibble to 4 and the variant bits (`0..15` → `00010203-0405-4607-8809-0a0b0c0d0e0f`). With `buf`, writes the 16 bytes into it at `offset` and returns `buf`. |
| `serializeError(err)` | `{ message, stack, name, cause? }`, `cause` serialised recursively when present |
| `RuleError` | `new RuleError({ error, ruleId?, method?, errorNode? })` → object with `name` (the wrapped error's name), `message` = `<original message> Skipping <ruleId> rule.`, `ruleId`, `method`, and `stack`, `cause`, `errorNode` when given; own enumerable keys `name, message, ruleId, method` (`'inner'`/`'r'` → `inner Skipping r rule.`) |
| `DqElement` | `new DqElement(element, { absolutePaths? })`; `toJSON()` → `{ selector, source, xpath, ancestry, nodeIndexes, fromFrame }`. Selector computation needs a tree: outside `setup()` it throws `Error` `Expect axe._selectorData to be set up`. `DqElement.mergeSpecs(child, parentFrame)` prefixes the child's per-frame arrays with the parent frame's. |
| `nodeSerializer` | `toSpec(nodeOrVNode)` → serialised element (keys as above); `dqElmToSpec(dq, options?)`; `mergeSpecs(nodeSpec, parentSpec)`; `update({ toSpec, mergeSpecs })` replaces serialisation for results (custom serialisers) |
| `querySelectorAll(vNode, selector)` (docs) | array of virtual nodes in flattened-tree order matching `selector` (the supported subset: type, class, id, universal, `:not()`, descendant and child combinators, attribute `=`, `^=`, `$=`, `*=`); walks open shadow trees. Without a tree, throws `TypeError`. |
| `getRule(id)` (docs) | the rule object (has `id`, `selector`, …); unknown id throws `Error` `Cannot find rule by id: <id>` |
| `getFlattenedTree(node?, shadowId?)` (docs) | builds and returns `[rootVirtualNode]` for `node`; `<slot>` elements are replaced by what they render; comments are omitted. **Side effect:** it replaces the cached tree used by `commons` (**obs**: after calling it on a custom element, lookups of nodes outside that element failed). |
| `getNodeFromTree(node)` (docs; older form `(vTree, node)`) | the virtual node for a DOM node, or `undefined`/`null` when not in the tree |
| `queue()`, `sendCommandToFrame()`, `toArray()` | used by the plugin docs' example; `queue()` returns `{ defer(fn), then(cb), abort() }`; `sendCommandToFrame(frame, data, cb)` posts a command to a frame's registered plugin command |

## `axe.commons` (documented members only)

| Member | Behaviour |
|---|---|
| `aria.getRoleType(roleOrElementOrVNode)` | the role's category: `'widget'`, `'structure'`, `'landmark'`, `'composite'`, `'window'`, `'abstract'`, or a DPUB/graphics supertype; `null` for unknown roles or elements without a role (`['button','main','list','nope',null,<input>]` → `['widget','landmark','structure',null,null,'widget']`) |
| `aria.implicitRole(el)` | the native role (`concepts-roles.md`); `null` when none |
| `aria.label(el)` | the name given by `aria-labelledby` or `aria-label` only, else `null` |
| `dom.isFocusable(el)` / `dom.isNativelyFocusable(el)` | `concepts-focus-lang.md` |
| `dom.isVisible(el, screenReader?)` | legacy visibility test (`concepts-visibility.md`) |
| `dom.getComposedParent(el)` | parent in the flattened tree: a shadow-root child's parent is the host element |
| `dom.getRootNode(el)` | the `Document` or the open `ShadowRoot` containing `el` |
| `dom.getNodeGrid(vNode)` | a spatial grid of the page (`{ container, cells, boundaries }` + methods in `.d.ts`); cells are opaque |
| `text.accessibleText(el, { inControlContext?, inLabelledByContext? })` | accessible name as axe computes it (`concepts-accessible-name.md`). `inControlContext: true` makes a form control contribute its value instead of its label (`<label for=i>L</label><input id=i>` → `'L'` normally, `''` in control context). |

All `commons` functions require a tree: call them inside `setup()`/`teardown()` or from rule code.

# Concept: accessible name, as the engine computes it

Basis: W3C Accessible Name and Description Computation 1.2 (accname) and HTML-AAM §4 (native
naming). The engine's function `commons.text.accessibleText(el)` implements a variant; rules that
test names (`button-name`, `link-name`, `label`, `image-alt`, `aria-*-name`, `frame-title`,
`label-content-name-mismatch`, …) use it. The behaviour below is observed (probes `names.mjs`,
`names2.mjs`) unless marked as spec. Deviations from accname are flagged **DEV**.

## Algorithm outline (in precedence order for the element being named)

1. **aria-labelledby** — space-separated idrefs resolved in the element's own root (document or
   shadow root; a reference across a shadow boundary does not resolve). Referenced elements are
   joined with a single space, in attribute order. A referenced element is used even if it is
   hidden; inside a referenced element that is **not** hidden, hidden descendants are skipped; a
   referenced element that **is** hidden contributes all its text (`Hid den`). The element may
   reference itself (its content is used). References are not followed recursively: a referenced
   element's own `aria-labelledby` is ignored (spec step 2B). If no reference resolves, fall
   through (to `aria-label` in the example `aria-labelledby="nope" aria-label="fallback"` →
   `fallback`).
   Observed (black-box: conformance/cases/label/71-labelledby-self-and-raw-text.html,
   button-name/72-noscript.html): a form control that lists its own id gets no text from
   itself (`<input id=a aria-labelledby=a value=x>` has no name; a `<button>` naming itself
   still gives its content), and `script`, `style` and `noscript` give no text, as a reference
   target or as content.
   An `<input type=hidden>` gives no value, as a reference target or embedded in content,
   though its `title` still names it (black-box:
   conformance/cases/label/72-labelledby-hidden-input.html).
2. **aria-label** — when its trimmed value is non-empty (`" "` is ignored and content is used;
   `"  pad  "` → `pad`). That holds only for the element being named. On any other element —
   a descendant, a label, an `aria-labelledby` target — a white-space-only `aria-label`
   still replaces that element's content and contributes no text: `<button><span
   aria-label=" ">Name</span></button>` has no name, and `<label for=i aria-label="
   ">Name</label>` gives `i` no label text. An empty `aria-label=""` is ignored everywhere
   (observed, black-box: conformance/cases/label/70-blank-aria-label.html,
   button-name/70-blank-aria-label.html).
3. **Native host-language label** (HTML-AAM), per element:
   - `input` (text-like), `select`, `textarea`: `<label for>` elements and wrapping `<label>`,
     multiple labels joined with a space (`A B`); a hidden (`display:none`) label contributes
     nothing (→ `''`); inside a wrapping label the control being named is skipped
     (`<label>Color <select>…</select> pick</label>` → `Color pick`), other embedded controls
     contribute their value (below);
   - `input type=submit/reset`: `value`, else the defaults `Submit` / `Reset`; `type=button`
     without value → `''`; `type=image`: `alt`, else `Submit` (HTML-AAM default);
   - `img`, `area`, `input type=image`: `alt` (an `alt` of only whitespace counts as empty);
   - `fieldset` → its `legend`; `figure` → `figcaption`; `table` → `caption`; `svg` → child
     `<title>`; `details`/`summary` → summary content; a MathML `<math>` root contributes no
     text from its content, only from `aria-label`/`aria-labelledby` (`<button><math><mi>x</mi>
     </math></button>` has no name; black-box: conformance/cases/button-name/71-math-content.html);
   - `button`: its **content** is used even when a `<label for>` points at it (**DEV** against
     HTML-AAM's order: `<label for=b>LBtn</label><button id=b>Content</button>` → `Content`).
4. **Name from content** — for the content-named roles of WAI-ARIA 1.2 (button, link, heading,
   cell, tab, option, menuitem, treeitem, tooltip, …) and whenever recursion has started: the
   text of the flattened-tree children in order, each child contributing its own computed name
   (its `aria-labelledby`/`aria-label`/native text alternative/content). `accessibleText` applies
   this to **any** element it is asked about, including generic `div`s (`<div>Text</div>` →
   `Text`); rules decide separately whether a role may be named from content.
5. **Tooltip** — `title` attribute when nothing else produced text (`<img title="Tip">` → `Tip`,
   `<a href title="Tit"></a>` → `Tit`, `<input title="T1">` → `T1`).
6. **Placeholder** — `placeholder` on text inputs as a last resort (`Search`). `aria-placeholder`
   is not used (→ `''`).

## Content traversal details

- Children hidden from assistive technology (`aria-hidden="true"`, `display:none`,
  `visibility:hidden`) are skipped; visually hidden but AT-visible text **is** included
  (1px-clip "sr-only" span → its text). `concepts-visibility.md`.
- CSS generated content (`::before`/`::after`) is **not** included (**DEV**: accname 1.2 includes
  it): `a.b::before{content:"Pre "}` on `<a>Post</a>` → `Post`.
- Whitespace: runs of white space, including `&nbsp;` and newlines, collapse to one space and the
  result is trimmed (`"  a \n  b  "` → `a b`, `a&nbsp;&nbsp;b` → `a b`). `<br>` yields a space.
- Spacing between children follows CSS display: block-level children are separated by a space
  (`<div>One</div><div>Two</div>` → `One Two`); inline siblings are concatenated without a space
  (`<span>One</span><span>Two</span>` → `OneTwo`, `<span aria-label="Inner">x</span>y` →
  `Innery`).
- A child `img` contributes its `alt` (`Home`; empty `alt` contributes nothing, so
  `<button><img alt=""></button>` → `''`); `role="img"` with `aria-label` contributes the label
  (`Star rated`); a child `svg` contributes its `<title>`; a child with only `title` contributes the
  title; `abbr` contributes its text, not its title (`WWW`).
- Descendants of any role contribute while recursing (`<button><div role=list>…Item</div></button>`
  → `Item`).
- Shadow DOM: the flattened tree is walked, so slotted light content appears at the slot's
  position (`Shadow <slot> text` with light `Light` → `Shadow Light text`).
- `role="presentation"`/`none` on an image removes its alt from the name (`<img role=presentation
  alt="x">` → `''`).

## Embedded controls (spec step 2C/2E, used while recursing or in labels)

| Embedded control | Contributes (obs) |
|---|---|
| text input / textbox | its current value (`Qty <input value=3>` → `Qty 3`) |
| `select` / combobox / listbox | the selected option's text (`Choose Red`) |
| range role (slider, spinbutton, …) | `aria-valuenow` (**DEV**: `aria-valuetext` is ignored: `valuenow=5 valuetext=five` → `5`) |

With `accessibleText(el, { inControlContext: true })` the element itself is treated as an
embedded control (an empty input → `''`). `textarea` content and `select` options are not the name
of the control itself (`<textarea>typed</textarea>` alone → `''`; `<select><option
selected>Opt</option></select>` alone → `''`).

## Observed examples (role from `getRole` in parentheses)

| Input | Name |
|---|---|
| `<button>Save</button>` (button) | `Save` |
| `<button aria-label="Close">X</button>` | `Close` |
| `<span id=l1>First</span><span id=l2>Second</span><button aria-labelledby="l1 l2" aria-label="ignored">` | `First Second` |
| `<span id=c1 aria-labelledby=c2>c1text</span>` referenced by a button | `c1text` |
| `<img alt="">` (presentation) | `''` |
| `<img>` (img) | `''` |
| `<label>Email <input></label>` (textbox) | `Email` |
| `<label for=i5>Lab</label><input id=i5 aria-label="Aria">` | `Aria` |
| `<a href><span aria-hidden=true>X</span><span style="display:none">Y</span>Z</a>` | `Z` |
| `<h2>Head <span>ing</span></h2>` | `Head ing` |
| `<h2><img alt="Logo"> Title</h2>` | `Logo Title` |
| `<iframe title="Frame">` (no role) | `Frame` |
| `<div role=button>Qty <input value="3"></div>` | `Qty 3` |
| aria-labelledby inside a shadow root pointing at a document id | falls back to content (`In`) |

## Description

`aria-describedby` never contributes to the name (`<button aria-describedby=d>Name</button>` →
`Name`).

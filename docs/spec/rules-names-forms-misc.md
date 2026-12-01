# autocomplete-valid, label-content-name-mismatch, nested-interactive

Notation: rules-aria-00-conventions.md. Token tables: rules-aria-tables-values.md §3.

## autocomplete-valid

- Tags: `cat.forms, wcag21aa, wcag135, EN-301-549, EN-9.1.3.5, ACT, RGAAv4, RGAA-11.13.1`
- Impact serious. Enabled. WCAG 1.3.5. ACT `73f2c2` (autocomplete attribute has valid value).

### Applicability
Rendered, non-aria-hidden `<input>`, `<select>` and `<textarea>` elements that have an
`autocomplete` attribute whose value is non-empty after trimming, and that are not `disabled`,
not `readonly`, not `aria-disabled="true"`. Inputs of type `hidden`, `button`, `submit`, `reset`
are N/A; `type=image` and `type=checkbox` are selected. `tabindex=-1` and `role=none` each
alone do not exclude. Other elements (`div`, `form`) are N/A. Also N/A (observed, black-box:
conformance/cases/autocomplete-valid/26-aria-readonly.html to
28-role-without-widget-not-focusable.html):
- `aria-readonly` equal to `true`, ASCII case ignored, not trimmed (`" true "` stays selected);
- a negative `tabindex` (HTML integer parsing: `" -1"` and `-1x` count, `-0` does not) together
  with a `role` attribute, even an empty one, whose whole value (trimmed, ASCII case ignored)
  is not one of `button checkbox combobox gridcell link listbox menuitem menuitemcheckbox
  menuitemradio option progressbar radio scrollbar searchbox slider spinbutton switch tab
  textbox treeitem`. So `role=none`, `role=""`, `role=generic`, `role=tabpanel`,
  `role=separator`, `role=grid`, `role=doc-backlink` and `role="textbox none"` exclude a field
  with `tabindex=-1`; `role=" TEXTBOX "` and no role attribute do not.

### Check `autocomplete-valid` (all)
The value is lower-cased (ASCII), trimmed and split on white space, Unicode white space
included (`&nbsp;`, U+3000: `"email&nbsp;webauthn"` is two tokens and passes; black-box:
conformance/cases/autocomplete-valid/29-unicode-white-space.html). It is valid when it is:
- a single state term: `on`, `off`, or one from option `stateTerms` (default per the public
  check-options doc and confirmed black box: `none`, `false`, `true`, `disabled`, `enabled`,
  `undefined`, `null`); state terms combined with anything else fail (`on email`,
  `true email`, `off webauthn`);
- otherwise the HTML autofill detail grammar, in order:
  1. optional one `section-<name>` token (non-empty name; `section-` alone fails);
  2. optional `shipping` or `billing`;
  3. then either a field name (tables-values §3 list A), or a contact token
     (`home`, `work`, `mobile`, `fax`, `pager`) followed by a contact field name (list B:
     `tel` and the `tel-*` family, `email`, `impp`; black box confirmed `tel`, `email`, `impp`
     pass and `name`, `street-address`, `url` fail after a contact token);
  4. optional `webauthn` as the last token (accepted after any field name).
  Exactly one field name is required; duplicates, misplaced tokens, a modifier without a field
  (`shipping`, `home`, `section-x`) or a field before its modifier (`tel home`) fail.
- If the field position holds a token from option `ignoredValues` (default `text, pronouns,
  gender, message, content`), the result is **incomplete** instead of fail (`home text`
  is incomplete too). With `ignoredValues: []` they fail.
data: null in every outcome.

Control type is **not** compared with the field (`<input type=checkbox autocomplete=email>`
passes).

### Outcome
V (serious) for an invalid value, I for an ignored value, P otherwise.

### Black-box cases (`<input aria-label=a autocomplete="…">` unless shown)
| # | Value / input | Outcome |
|---|---|---|
| 1 | `email`, `Email`, `  email  `, `HOME EMAIL` | P all[autocomplete-valid] |
| 2 | `nope`, `birthday`, `first-name`, `zip`, `phone` | V imp=serious all[autocomplete-valid] |
| 3 | `on`, `off`, `OFF`, `none`, `false`, `disabled`, `null` | P |
| 4 | `on email`, `off email`, `true email` | V |
| 5 | `text`, `gender`, `pronouns`, `message`, `content`, `home text`, `section-x text` | I imp=serious |
| 6 | `text` with options `{"checks":{"autocomplete-valid":{"options":{"ignoredValues":[]}}}}` | V |
| 7 | `nope` with options `{…"stateTerms":["nope"]…}` | P |
| 8 | `section-a shipping name`, `section-x email`, `billing home tel`, `shipping cc-name` | P |
| 9 | `shipping section-a name`, `section-`, `section-x`, `shipping`, `home` | V |
| 10 | `home email`, `work tel`, `mobile tel`, `fax tel`, `pager tel`, `home impp` | P |
| 11 | `home name`, `home street-address`, `work url`, `tel home`, `tel-national home` | V |
| 12 | `email webauthn`, `username webauthn`, `name webauthn`, `work email webauthn` / `webauthn` | P / V |
| 13 | `email email` | V |
| 14 | `<input type=checkbox autocomplete=email>`, `type=range` with `email`, `type=tel` with `email` | P |
| 15 | `<input type=checkbox autocomplete=foo>` | V |
| 16 | `autocomplete=""`, `" "`; `type=hidden`/`button`/`submit`/`reset`; `disabled`, `readonly`, `aria-disabled=true`, `display:none`, `aria-hidden=true` | N/A |
| 17 | `tabindex=-1` with `foo`; `role=none` with `foo` | V |
| 18 | `<select … autocomplete=country>` / `foo`; `<textarea … autocomplete=street-address>` / `foo` | P / V |
| 19 | `<div autocomplete=email>x</div>`, `<form autocomplete=foo>` | N/A |

### Deviations from ACT 73f2c2 / HTML
- ACT and HTML require the field to be appropriate for the control type (e.g. no `email` on a
  checkbox); axe does not check this.
- `none`, `false`, `true`, `disabled`, `enabled`, `undefined`, `null` are not HTML tokens; axe
  accepts them alone. ACT excludes `on`/`off` only.
- HTML restricts which fields may be followed by `webauthn`; axe accepts it after any field.
- The `ignoredValues` review outcome is axe-specific.

## label-content-name-mismatch

- Tags: `cat.semantics, wcag21a, wcag253, EN-301-549, EN-9.2.5.3, RGAAv4, RGAA-6.1.5`
- Impact serious. **Enabled by default in 4.14** (CHANGELOG). WCAG 2.5.3. ACT `2ee8b8`
  (visible label is part of accessible name).

### Applicability
Rendered, non-aria-hidden elements that (a) have a widget role, read from the whole `role`
value (several tokens give the native role, so `<div role="foo button">` is N/A and
`<button role="heading button">` applies; black-box:
conformance/cases/label-content-name-mismatch/41-role-tokens.html), that supports name from content
(observed: button, link, menuitem, menuitemcheckbox, menuitemradio, checkbox, radio, switch, tab,
option), (b) have a non-empty `aria-label` or an `aria-labelledby`, and (c) have non-empty visible
text content. Non-widget roles (`region`), icon-only content and `<input type=button value>`
(no text content) are N/A.

### Check `label-content-name-mismatch` (any)
Compare the visible text content (hidden descendants dropped; text in parentheses ignored) with
the accessible name, both normalised: case folded, whitespace collapsed, precomposed
diacritics folded (`Café` matches `Cafe`), CJK/full-width normalised (CHANGELOG). Every other
character that is not a letter or digit (punctuation, symbols, emoji, soft hyphen, zero-width
and bidi format characters, combining marks) separates words rather than vanishing: `Save-file`
matches "Save file" but not "Savefile" (black-box:
conformance/cases/label-content-name-mismatch/40-separators.html).
- Pass when the visible text, as a contiguous run of whole words in the same order, occurs in
  the name (`report` in "Download the report"; `save` in "SAVE, file"; `Save  file` in
  "save   file").
- Fail when it does not (`Save` vs "Store", `Save` vs "Saved", `save file` vs "file save").
- Incomplete when the content (after trimming) is a single character other than an ASCII digit,
  or symbolic/private-use text (`X`, `a`, `→`, U+E001, `²`, `½`, Arabic-Indic `٣`, full-width
  `３`). A single ASCII digit `0`-`9` is not exempt: it is compared as an ordinary word (`3` in
  "Page 3" passes, `3` vs "Page 4" fails), and so is a digit with trailing punctuation (`3.`).
  Also incomplete for roles whose name may carry a value text: checkbox
  (`{messageKey:"valueText"}`), radio, switch, option, menuitemcheckbox (data null).
Options (public doc): `pixelThreshold` (default 0.1) and `occurrenceThreshold` (default 3) tune
ligature-font detection; ligature-icon text is ignored.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<button aria-label="Save file">Save</button>` | P any[label-content-name-mismatch] |
| 2 | `<button aria-label="Store">Save</button>` | V imp=serious any[label-content-name-mismatch] |
| 3 | `<button>Save</button>`; `<button aria-label="">Save</button>` | N/A |
| 4 | `<button aria-label="SAVE, file">save</button>` | P |
| 5 | `<a href=# aria-labelledby=l>Next</a><span id=l>Go forward</span>` | V |
| 6 | `<button aria-label="Download the report">report</button>` | P |
| 7 | `<div role=region aria-label=Other>Text</div>`, `<button aria-label=Close><svg></svg></button>` | N/A |
| 8 | `<button aria-label=Close>X</button>`, `aria-label=Next>→`, `aria-label=Menu>&#xE001;` | I |
| 9 | `<button aria-label="Saved">Save</button>`, `aria-label=Okay>OK` | V |
| 10 | `<div role=menu><div role=menuitem aria-label=Delete>Remove</div></div>` | V |
| 11 | `<div role=checkbox aria-checked=false aria-label=Yes>Agree</div>` | I {"messageKey":"valueText"} |
| 12 | `<button aria-label=Buy>Buy <span style=display:none>now please</span></button>` | P |
| 13 | `<button aria-label="Buy now">Buy now (2 left)</button>` | P |
| 14 | `<button aria-label="file save">save file</button>` | V |
| 15 | `<div role=tablist><div role=tab aria-label=Two>One</div></div>` | V |
| 16 | `<button aria-label=Store hidden>Save</button>`, `<input type=button value=Save aria-label=Store>` | N/A |
| 17 | `aria-label="Page 3">3`, `"Step 7 of 9">7`, `"Page 0">0`, `"3">3`, `"Page 3">  3  `, `"Page 3">3.`, `"Page 3"><span>3</span>` | P |
| 18 | `aria-label="Page 4">3`, `"Step 8">7`, `"Page 4">3.` | V |
| 19 | `aria-label="Page ٣">٣`, `"Page ٤">٣`, `"Level ²">²`, `"Half ½">½`, `"Page ３">３`, `"Page 3">３`, `"Item a">a`, `"Item b">a`, `"a">a`, `"Close X">X` | I (data null) |
| 20 | `aria-label="Page 12">12`, `"Page 3 now">3 now` | P; with "Page 13" / "Page 4 now": V |

Rows 17-20 abbreviate `<button aria-label="L">T</button>` as `"L">T`.

Deviation: ACT 2ee8b8 requires the visible label text to be contained in the name, allowing
any position, and does not send value-text roles to review.

## nested-interactive

- Tags: `cat.keyboard, wcag2a, wcag412, TTv5, TT6.a, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact serious. Enabled. WCAG 4.1.2. ACT `307n5z` (element with presentational children has
  no focusable content).

### Applicability
Rendered, non-aria-hidden elements whose effective role (explicit or implicit) has
"children presentational" in WAI-ARIA 1.2: button (incl. `<button>`, `<summary>`), checkbox,
img, math, menuitemcheckbox, menuitemradio, meter, option, progressbar, radio, scrollbar,
separator (incl. `<hr>`), slider (incl. `<input type=range>`), switch, tab. Not: link, menuitem,
treeitem, gridcell, heading, textbox, combobox, searchbox, spinbutton.

### Check `no-focusable-content` (any)
Fails when a descendant (open shadow content included) is focusable **and** has a widget role
(button, link, textbox, …). Focusable descendants without a widget role (`span tabindex=0`,
`img tabindex=0`, `role=region tabindex=0`, `iframe`, `contenteditable`) do not count. Disabled
and hidden descendants do not count. A widget descendant with `tabindex=-1` still fails, with
data `{messageKey:"notHidden"}`. relatedNodes: the offending descendants. Otherwise data null.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=button tabindex=0>a <button>b</button></div>` | V div imp=serious any[no-focusable-content rel=[["button"]]]; P inner button |
| 2 | `<button>a <a href=#>b</a></button>` | V rel [["a"]] |
| 3 | `<button>a</button>`; `<div role=button></div>` | P |
| 4 | `<button>a <span tabindex=-1>b</span></button>`, `<span tabindex=0>`, `<span tabindex=0 aria-label=q>` | P |
| 5 | `<button>a <span tabindex=0 role=button>b</span></button>` | V rel [["span"]] |
| 6 | `<button>a <a href=# tabindex=-1>b</a></button>` | V {"messageKey":"notHidden"} rel [["a"]] |
| 7 | `<div role=link tabindex=0>a <input></div>`, `<a href=#>a <button>b</button></a>` | N/A for the link |
| 8 | `<div role=listbox aria-label=l><div role=option aria-selected=false>a <button>x</button></div></div>` | V option |
| 9 | `<details><summary>a <a href=#>b</a></summary>x</details>` | V summary |
| 10 | `<div role=tree><div role=treeitem>a <button>x</button></div></div>` | treeitem N/A |
| 11 | `<button><a href=#>b</a><input></button>` | V rel [["a"],["input"]] |
| 12 | `<div role=button tabindex=0 id=h></div>`, shadow `<a href=#>x</a>` | V rel [[["#h","a"]]] |
| 13 | `<div role=img aria-label=i><a href=#>x</a></div>`, role math/radio/switch/scrollbar with a link | V |
| 14 | `<div role=button tabindex=0>a <button disabled>b</button></div>` | P |
| 15 | `<div aria-hidden=true><button><a href=#>x</a></button></div>` | N/A |
| 16 | `<input type=checkbox aria-label=a>`, `<progress>`, `<meter>`, `<hr>`, `<img alt=x src=a.png>` | P |

Deviation: ACT 307n5z fails any focusable descendant in sequential focus order; axe ignores
focusable descendants without a widget role (case 4) and fails `tabindex=-1` widgets (case 6).

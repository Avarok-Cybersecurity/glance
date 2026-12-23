# Accessible-name rules for custom ARIA widgets

Rules: aria-command-name, aria-input-field-name, aria-toggle-field-name, aria-meter-name,
aria-progressbar-name, aria-tooltip-name, aria-tab-name. Notation: rules-aria-00-conventions.md.

## Shared behaviour

### Selection
Each rule selects rendered, non-aria-hidden elements whose `role` attribute value is **exactly**
one of the rule's role names: the match is on the whole attribute string and case-sensitive.
`role="TEXTBOX"`, `role="foo textbox"` and `role="textbox foo"` are all N/A. Shadow-DOM elements
are selected.

Native interactive HTML elements are excluded from these rules even when they carry the role,
because their own rules (button-name, link-name, label, select-name…) cover them:
`<button>`, `<a href>`, `<input>`, `<select>`, `<textarea>`. Observed exclusions:
`<button role=button>`, `<a href role=link>`, `<input role=button>`, `<a href role=menuitem>`,
`<button role=menuitem>`, `<input role=textbox>`, `<select role=listbox>`,
`<textarea role=textbox>`, `<input type=checkbox role=switch>`, `<button role=switch>`,
`<button role=tab>`. Not excluded: `<a role=link>` without href, `<progress role=progressbar>`.

An SVG `svg` element is never selected, whatever its role, nested in another `svg` or not; its
descendants (`rect`, `g`…) are (observed, black-box: conformance/cases/aria-command-name/
23-svg-button.html, 25-svg-math-other-roles.html, for all seven rules).

### Name checks (any)
| Check | Passes when | data on failure |
|---|---|---|
| `has-visible-text` | the element's subtree text (AccName "name from content": rendered text, `img` alt, `svg` title, open shadow content; hidden and aria-hidden text excluded) is non-empty after whitespace trimming. A MathML `math` root always fails it, whatever its content; its descendants (`mrow`, `mi`…) do not (observed, black-box: conformance/cases/aria-command-name/24-math-button.html) | null |
| `aria-label` | `aria-label` is non-empty after trimming | null |
| `aria-labelledby` | `aria-labelledby` references at least one element whose computed text is non-empty | null |
| `non-empty-title` | `title` is non-empty after trimming | `{messageKey:"noAttr"}` when absent, `{messageKey:"emptyAttr"}` when empty or whitespace |

Rules for roles that do not take their name from content omit `has-visible-text`.

### Check `no-implicit-explicit-label` (none) — input and toggle field rules only
When the element passes a name check but an HTML `<label>` is also associated with it (wrapping
it, or `for=` its id), the result is **incomplete**: a label element does not name a non-form
element, so a reviewer must confirm the names match. It is **not** incomplete (it passes) when the label
text is part of the accessible name (observed, black-box:
conformance/cases/aria-input-field-name/32-name-contains-label-text.html,
33-wrapping-label-own-name.html, aria-toggle-field-name/32-name-contains-label-text.html):

- the label text is the text of every associated label (explicit `for` labels and the wrapping
  label, in tree order, labels hidden from assistive technology left out) joined with a space,
  whitespace collapsed; inline children concatenate without a space as in a name;
- inside its own label the control contributes only its `aria-label`, or else its `title`;
  never its content, its value or its `aria-labelledby` (`<label>Vol <span role=textbox
  aria-label=Vol>` gives "Vol Vol", so its name "Vol" does not contain it);
- the comparison ignores case and is a substring test: label "Agree" passes a checkbox named
  "Disagree"; labels "Name" then "Other" pass a name "Name Other" and not "Other Name";
- empty label text passes.

data: the role string (e.g. `"textbox"`).
In a pass it is listed with the same data.

### Outcome
V when every any-check fails (impact serious, rule impact for all seven). I when an any-check
passed but `no-implicit-explicit-label` could not decide. P otherwise.

## aria-command-name
- Tags: `cat.aria, wcag2a, wcag412, TTv5, TT6.a, EN-301-549, EN-9.4.1.2, ACT, RGAAv4, RGAA-11.9.1`
- Impact serious. WCAG 4.1.2. ACT `97a4e1` (button has non-empty accessible name).
- Roles: `button`, `link`, `menuitem`. Checks any: has-visible-text, aria-label,
  aria-labelledby, non-empty-title. No none-checks.

## aria-input-field-name
- Tags: `cat.aria, wcag2a, wcag412, TTv5, TT5.c, EN-301-549, EN-9.4.1.2, ACT, RGAAv4, RGAA-11.1.1`
- Impact serious. WCAG 4.1.2. ACT `e086e5` (form field has non-empty accessible name).
- Roles: `combobox`, `listbox`, `searchbox`, `slider`, `spinbutton`, `textbox`.
- Extra exclusion: a `role=combobox` element that contains a native text `<input>` descendant
  (the ARIA 1.0 combobox pattern) is N/A.
- Checks any: aria-label, aria-labelledby, non-empty-title (content does **not** name the
  field); none: no-implicit-explicit-label.

## aria-toggle-field-name
- Tags: same as aria-input-field-name. Impact serious. WCAG 4.1.2. ACT `e086e5`.
- Roles: `checkbox`, `menuitemcheckbox`, `menuitemradio`, `radio`, `switch`, `option`.
- Checks any: has-visible-text, aria-label, aria-labelledby, non-empty-title; none:
  no-implicit-explicit-label.

## aria-meter-name and aria-progressbar-name
- Tags: `cat.aria, wcag2a, wcag111, EN-301-549, EN-9.1.1.1, RGAAv4, RGAA-11.1.1`
- Impact serious. WCAG 1.1.1. No ACT id.
- Roles: `meter` (native `<meter>` without role is N/A) and `progressbar` (native `<progress>`
  without role is N/A; with `role=progressbar` it is selected).
- Checks any: aria-label, aria-labelledby, non-empty-title. Content does not count.

## aria-tooltip-name
- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2`. Impact serious. WCAG 4.1.2.
- Role `tooltip`. Checks any: has-visible-text, aria-label, aria-labelledby, non-empty-title.

## aria-tab-name
- Tags: `cat.aria, wcag2a, wcag412, TTv5, TT5.c, EN-301-549, EN-9.4.1.2, ACT, RGAAv4, RGAA-7.1.1`
- Impact serious. WCAG 4.1.2. No ACT id listed in axe's metadata.
- Role `tab` (a tab outside a tablist is still selected). Checks as aria-tooltip-name.

## Black-box cases
`E4` below abbreviates the failing list `any[has-visible-text; aria-label; aria-labelledby;
non-empty-title={"messageKey":"noAttr"}]`; `E3` is the same without has-visible-text.

| # | Rule | Input | Outcome |
|---|---|---|---|
| 1 | command | `<div role=button tabindex=0></div>` | V div imp=serious E4 |
| 2 | command | `<span role=link tabindex=0></span>` | V E4 (link-name is N/A for it) |
| 3 | command | `<div role=menu><div role=menuitem></div></div>` | V E4 |
| 4 | command | `<div role=button>Go</div>` | P any[has-visible-text] |
| 5 | command | `<div role=button aria-label=Go>`, `aria-labelledby=l` (span#l Go), `title=Go` | P any[aria-label] / any[aria-labelledby] / any[non-empty-title] |
| 6 | command | `<button role=button></button><a href=# role=link></a>` | N/A |
| 7 | command | `<a role=link></a>` | V E4 |
| 8 | command | `<span role=button><img src=a.png alt=Go></span>` | P has-visible-text |
| 9 | command | `<div role=BUTTON></div>`, `<div role="foo button"></div>` | N/A |
| 10 | command | `<div role=button>   </div>` | V E4 |
| 11 | command | `<div id=h></div>`, shadow `<div role=link></div>` | V [["#h","div[role=\"link\"]"]] |
| 12 | command | `<div role=menu><div role=menuitemcheckbox aria-checked=false></div></div>` | N/A |
| 13 | input | six roles empty (`combobox aria-expanded=false`, `listbox`, `searchbox`, `slider aria-valuenow=1`, `spinbutton`, `textbox`) | V each, E3 |
| 14 | input | `<div role=textbox aria-label=Name></div>` | P any[aria-label] none[no-implicit-explicit-label="textbox"] |
| 15 | input | `<div role=textbox>hello</div>` | V E3 |
| 16 | input | `<label for=t>Name</label><div id=t role=textbox></div>` | V E3 |
| 17 | input | `<label for=t>Name</label><div id=t role=textbox aria-label=Other></div>` | I none[no-implicit-explicit-label="textbox"] |
| 18 | input | `<label>Name <span role=textbox aria-label=Name></span></label>` | I (even when names match) |
| 19 | input | `<div role=combobox aria-expanded=false><input aria-label=x></div>` | N/A |
| 20 | input | `<div role=combobox aria-expanded=false aria-label=Pick><div role=textbox></div></div>` | P combobox; V inner textbox |
| 21 | input | `<input role=textbox><select role=listbox></select>` | N/A |
| 22 | input | `<div role=textbox aria-label="  "></div>`; `<div role=textbox title=""></div>` | V E3; V with non-empty-title={"messageKey":"emptyAttr"} |
| 23 | input | `<div role=listbox><div role=option>a</div></div>` | V (option text does not name the listbox) |
| 24 | toggle | six roles empty (`checkbox`, `menuitemcheckbox`, `menuitemradio`, `radio`, `switch`, `option` in listbox) | V each, E4 |
| 25 | toggle | `<div role=checkbox aria-checked=false>Agree</div>` | P any[has-visible-text] none[no-implicit-explicit-label="checkbox"] |
| 26 | toggle | `<label for=c>Agree</label><div id=c role=checkbox aria-checked=false></div>` | V E4 |
| 27 | toggle | `<label>Agree <span role=checkbox aria-checked=false>x</span></label>` | I no-implicit-explicit-label="checkbox" |
| 28 | toggle | `<input type=checkbox role=switch>`, `<button role=switch aria-checked=false></button>` | N/A |
| 29 | toggle | `<div role=tree><div role=treeitem></div></div>` | N/A (treeitem not covered) |
| 30 | meter | `<div role=meter aria-valuenow=1></div>` | V E3 |
| 31 | meter | `<div role=meter aria-valuenow=1>Fuel</div>` | V E3 (content ignored) |
| 32 | meter | `<meter value=1></meter>`, `<div role=meter hidden></div>` | N/A |
| 33 | meter | `<label for=m>Fuel</label><div id=m role=meter aria-valuenow=1></div>` | V E3 |
| 33a | meter | `<div role=meter aria-valuenow=1 aria-label=Fuel>`, `title=Fuel`, `aria-labelledby=l` (span#l Fuel) | P any[aria-label] / any[non-empty-title] / any[aria-labelledby] |
| 33b | meter | `<div role=METER aria-valuenow=1></div>` | N/A |
| 34 | progressbar | `<div role=progressbar></div>`; `<progress role=progressbar></progress>` | V E3 both |
| 35 | progressbar | `<div role=progressbar aria-label=Load>`, `title=Load` | P |
| 36 | progressbar | `<div role=progressbar aria-labelledby=l></div><span id=l></span>` | V E3 |
| 37 | progressbar | `<div aria-hidden=true><div role=progressbar></div></div>` | N/A |
| 37a | progressbar | `<div role=progressbar>50%</div>` | V E3 (content ignored) |
| 37b | progressbar | `<progress value=1 max=3></progress>` | N/A |
| 37c | progressbar | `<div role="foo progressbar"></div>` | N/A |
| 38 | tooltip | `<div role=tooltip></div>` / `<div role=tooltip>Help</div>` | V E4 / P has-visible-text |
| 39 | tooltip | `<div role=tooltip title="  "></div>` | V non-empty-title={"messageKey":"emptyAttr"} |
| 40 | tooltip | `<div role=tooltip style=display:none></div>` | N/A |
| 40a | tooltip | `<div role=tooltip aria-label=Help>`, `<div role=tooltip title=Help>` | P any[aria-label] / any[non-empty-title] |
| 40b | tooltip | `<div role=tooltip> </div>` | V E4 |
| 40c | tooltip | `<div id=h></div>`, shadow `<div role=tooltip></div>` | V [["#h","div[role=\"tooltip\"]"]] |
| 40d | tooltip | `<div role=TOOLTIP></div>` | N/A |
| 41 | tab | `<div role=tablist><div role=tab></div></div>` | V E4 |
| 42 | tab | `<div role=tablist><div role=tab><img src=a.png alt=One></div></div>` | P has-visible-text |
| 43 | tab | `<div role=tablist><button role=tab></button></div>` | N/A |
| 44 | tab | `<div role=tab></div>` (no tablist) | V E4 |
| 44a | tab | `<div role=tablist><div role=tab>One</div></div>` | P any[has-visible-text] |
| 44b | tab | tabs with `aria-label=One`, `title=One`, `aria-labelledby=l` | P each |
| 44c | tab | `<div role=tablist><div role=tab hidden></div></div>` | N/A |

## Deviations
- AccName 1.2 allows `checkbox`, `radio`, `switch`, `option`, `menuitem*`, `tab`, `tooltip`,
  `button`, `link` to be named from content, and `meter`/`progressbar` not; axe matches this
  split. ACT e086e5 counts an HTML `<label>` association as a source of name only for native
  controls, matching axe's failure in case 16, but ACT would pass case 17/18 where axe reviews.
- Selection by exact attribute value means fallback role lists and upper-case role values are
  never checked by these rules, although the other ARIA rules resolve them.
- CSS generated content (`::before`/`::after`) is part of name from content in AccName 1.2; see
  button-name for the observation that axe ignores it.

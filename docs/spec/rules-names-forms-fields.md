# label, select-name, form-field-multiple-labels

Notation: rules-aria-00-conventions.md. `implicit-label`, `explicit-label`,
`presentational-role` are defined in rules-names-forms-buttons-links.md; `aria-label`,
`aria-labelledby`, `non-empty-title` in rules-aria-names.md.

## Additional checks

| Check | Group | Behaviour | data |
|---|---|---|---|
| `non-empty-placeholder` | any | passes when `placeholder` is non-empty after trimming | `{messageKey:"noAttr"}` / `{messageKey:"emptyAttr"}` on failure |
| `hidden-explicit-label` | none | fails when a `<label for>` exists, the label is hidden (`display:none`) or aria-hidden, and the control has no other accessible name (no visible label, aria-label, aria-labelledby, title, placeholder) | null |

`explicit-label` data details (observed): visible label text gives `{explicitLabel:"<text>"}`;
when the only label is hidden with `display:none`, or is visually hidden by clipping, the check
still passes but its data is null; an `aria-hidden` label or a `visibility:hidden` label text
yields `{explicitLabel:""}` and the check fails. `aria-labelledby` pointing at a `hidden`
element still names the control (AccName rule), so it passes.
`implicit-label` data is always `{implicitLabel:"<text>"}`, even when the wrapping label is not
visible on screen (off-screen, `opacity:0`, sr-only clip, `display:contents`, or slotted into a
`display:none` `<slot>`); it is never null (observed, label/34-38).

## label

- Tags: `cat.forms, wcag2a, wcag412, section508, section508.22.n, TTv5, TT5.c, EN-301-549,
  EN-9.4.1.2, ACT, RGAAv4, RGAA-11.1.1`
- Impact critical. Enabled. WCAG 4.1.2. ACT `e086e5`.

### Applicability
Rendered, non-aria-hidden `<textarea>` and `<input>` elements except those whose type is
`hidden`, `button`, `submit`, `reset` or `image`. The type is read as the element's effective
type, so an unknown or upper-case type (`TEXT`, `foo`) behaves as text and is selected. Explicit
role does not matter (`<input role=combobox>` is selected and needs a label). `<select>` is
covered by select-name. Custom `role=textbox` elements are N/A here (aria-input-field-name).
Disabled controls are selected.

### Checks
any: `implicit-label`, `explicit-label`, `aria-label`, `aria-labelledby`, `non-empty-title`,
`non-empty-placeholder`, `presentational-role`. none: `hidden-explicit-label`.

### Outcome
V (critical) when all any-checks fail or `hidden-explicit-label` fails; P otherwise. In a pass,
`any` lists every any-check that passed (several can, case 12).

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<input>` | V imp=critical any[implicit-label; explicit-label; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}; non-empty-placeholder={"messageKey":"noAttr"}; presentational-role] |
| 2 | `<label for=i>Name</label><input id=i>` | P any[explicit-label={"explicitLabel":"Name"} rel=[["label"]]] none[hidden-explicit-label] |
| 3 | `<label>Name <input></label>` | P any[implicit-label={"implicitLabel":"Name"} rel=[["label"]]] |
| 4 | `<input placeholder=Name>` / `<input title=Name>` | P non-empty-placeholder / non-empty-title |
| 5 | `<input placeholder=" ">` | V, non-empty-placeholder={"messageKey":"emptyAttr"} |
| 6 | checkbox, radio, file, range, color, date, month, week, time, datetime-local, tel, url, password, search, email, number, `type=foo`, `type=TEXT`, `<textarea>` unlabeled | V each |
| 7 | `<input type=hidden>`, `type=button`, `submit`, `reset`, `image`, `<select>` | N/A |
| 8 | `<input style=display:none>`, `<input aria-hidden=true tabindex=-1>` | N/A |
| 9 | `<input role=none>` / `<input role=presentation disabled>` | V presentational-role={"messageKey":"focusable","role":"textbox"} / P presentational-role={"role":"presentation"} |
| 10 | `<label for=i></label><input id=i>` | V, explicit-label={"explicitLabel":""} rel=[["label"]] |
| 11 | `<label for=i style=display:none>Name</label><input id=i>` | V none[hidden-explicit-label] only |
| 12 | same hidden label plus `aria-label=Name` on the input | P any[explicit-label rel=[["label"]]; aria-label] |
| 13 | hidden label plus a second visible `<label for=i>` | P |
| 14 | `<label for=i aria-hidden=true>Name</label><input id=i>` | V explicit-label={"explicitLabel":""}; none[hidden-explicit-label] |
| 15 | `<label for=i><span style=visibility:hidden>Name</span></label><input id=i>` | V explicitLabel "" |
| 16 | `<label for=i>A</label><label>B <input id=i></label>` | P any[implicit-label={"implicitLabel":"B"}; explicit-label={"explicitLabel":"A"}] |
| 17 | `<input aria-labelledby=l><span id=l hidden>Name</span>` | P aria-labelledby |
| 18 | `<div id=h></div>`, shadow `<input>` | V [["#h","input"]] |
| 19 | `<input disabled>`, `<input role=combobox aria-expanded=false>` | V |
| 20 | `<div role=textbox contenteditable></div>` | N/A |
| 21 | sr-only (clipped) `<label for=i>Name</label>` | P explicit-label with data null |

### Deviations from ACT e086e5
- No verdict differences were found for plain cases: both accept `placeholder` and `title` as
  name sources (HTML-AAM uses them as last resorts).
- axe adds the `hidden-explicit-label` failure (case 11). Under AccName a `<label for>` still
  supplies its text when hidden, so ACT would pass case 11.

## select-name

- Tags: `cat.forms, wcag2a, wcag412, section508, section508.22.n, TTv5, TT5.c, EN-301-549,
  EN-9.4.1.2, ACT, RGAAv4, RGAA-11.1.1`
- Impact critical. Enabled. WCAG 4.1.2. ACT `e086e5`.
- Applicability: rendered, non-aria-hidden `<select>` elements (any role; disabled included).
- Checks any: `implicit-label`, `explicit-label`, `aria-label`, `aria-labelledby`,
  `non-empty-title`, `presentational-role`; none: `hidden-explicit-label`. No placeholder check.
- Outcome: as label.

| # | Input | Outcome |
|---|---|---|
| 1 | `<label for=s>Pick</label><select id=s><option>a</option></select>` | P any[explicit-label={"explicitLabel":"Pick"} rel=[["label"]]] none[hidden-explicit-label] |
| 2 | `<select><option>a</option></select>` | V imp=critical any[implicit-label; explicit-label; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}; presentational-role] |
| 3 | `<label>Pick <select>…</select></label>` | P implicit-label={"implicitLabel":"Pick"} |
| 4 | `aria-label=Pick`, `title=Pick`, `aria-labelledby=l` | P |
| 5 | `<select hidden>`, `<select style=display:none>`, `<select aria-hidden=true tabindex=-1>` | N/A |
| 6 | `<select role=none>…` | V presentational-role={"messageKey":"focusable","role":"combobox"} |
| 7 | `<label for=s> </label><select id=s>…` | V explicit-label={"explicitLabel":""} |
| 8 | `<select disabled>`, `<select placeholder=Pick>` (unlabeled) | V |
| 9 | `<label for=s style=display:none>Pick</label><select id=s>…` | V none[hidden-explicit-label] |
| 10 | case 9 plus `title=Pick` | P any[explicit-label; non-empty-title] |
| 11 | `<div id=h></div>`, shadow `<label for=s>Pick</label><select id=s>…</select>` | P [["#h","#s"]], rel [[["#h","label"]]] |

## form-field-multiple-labels

- Tags: `cat.forms, wcag2a, wcag332, TTv5, TT5.c, EN-301-549, EN-9.3.3.2, RGAAv4, RGAA-11.2.1`
- Impact moderate. Enabled. WCAG 3.3.2. No ACT id. Produces only P or I.
- Applicability: rendered, non-aria-hidden `<input>`, `<select>`, `<textarea>`. Observed N/A:
  `type=hidden` (not rendered), `type=button`, `<button>`. `submit`, `reset` and `image` were not
  recorded; treat them like `button` (unverified).
- Check `multiple-label` (none): collects the labels associated with the control (`<label for>`
  in the same tree plus every ancestor `<label>`, nested ones included). Labels hidden with
  `display:none` are dropped; `aria-hidden` and visually clipped labels are kept. If two or more
  remain: incomplete. relatedNodes: the kept labels (also on pass). data: null.
- Outcome: I (moderate) when two or more labels remain; P otherwise.

| # | Input | Outcome |
|---|---|---|
| 1 | `<label for=i>A</label><input id=i>` | P none[multiple-label rel=[["label"]]] |
| 2 | `<label for=i>A</label><label for=i>B</label><input id=i>` | I imp=moderate none[multiple-label rel=[["label:nth-child(1)"],["label:nth-child(2)"]]] |
| 3 | `<label for=i>A</label><label>B <input id=i></label>` | I rel [["label[for=\"i\"]"],["label:nth-child(2)"]] |
| 4 | second label `style=display:none` | P rel one label |
| 5 | both labels `display:none` | P, no related nodes |
| 6 | `<input aria-label=x>` | P |
| 7 | two labels for a `<select>` and for a `<textarea>` | I each |
| 8 | `<label>A <label>B <input></label></label>` | I rel [["label > label"],["body > label"]] |
| 9 | two labels, one `aria-hidden=true` | I |
| 10 | two labels, one clipped sr-only | I |
| 11 | two labels for `<input type=hidden>` / `<button>` / `<input type=button>` | N/A |
| 12 | two labels for `<input type=checkbox>` | I |

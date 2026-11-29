# button-name, input-button-name, link-name, summary-name

Notation: rules-aria-00-conventions.md. Check semantics for `has-visible-text`, `aria-label`,
`aria-labelledby`, `non-empty-title` are defined in rules-aria-names.md §Shared behaviour.

## Shared label and role checks

| Check | Passes when | data |
|---|---|---|
| `implicit-label` | the element is inside a `<label>` whose text (excluding the element) is non-empty | pass: `{implicitLabel: "<label text>"}`, relatedNodes = the label |
| `explicit-label` | a `<label for=id>` in the same tree has non-empty text | `{explicitLabel: "<text>"}`, relatedNodes = the label; on failure with an empty label, `{explicitLabel: ""}` and the label as related node |
| `presentational-role` | the element's effective role is `none`/`presentation` (the role token is honoured because the element is not focusable, e.g. `disabled`) | pass: `{role: "presentation"}`; fail when the token was overridden: `{messageKey: "focusable", role: "<resolved role>"}` |
| `button-has-visible-text` | as `has-visible-text`, for button elements | null |

Label text is the label's rendered text; text hidden with `visibility:hidden` gives
`explicitLabel: ""`. A label hidden with `display:none` still names the control for
`explicit-label`, but see `hidden-explicit-label` in rules-names-forms-fields.md.

## button-name

- Tags: `cat.name-role-value, wcag2a, wcag412, section508, section508.22.a, TTv5, TT6.a,
  EN-301-549, EN-9.4.1.2, ACT, RGAAv4, RGAA-11.9.1`
- Impact critical. Enabled. WCAG 4.1.2. ACT `97a4e1`, `m6b1q3`.
- Applicability: every rendered, non-aria-hidden `<button>` element, whatever its role
  attribute (a `<button role=link>` is still checked; `<div role=button>` is N/A here and goes to
  aria-command-name). Disabled buttons are included.
- Checks any: `button-has-visible-text`, `aria-label`, `aria-labelledby`, `non-empty-title`,
  `implicit-label`, `explicit-label`, `presentational-role`. No all/none checks.
- Outcome: V (critical) when all fail; P otherwise.

| # | Input | Outcome |
|---|---|---|
| 1 | `<button>Save</button>` | P any[button-has-visible-text] |
| 2 | `<button></button>` | V imp=critical any[button-has-visible-text; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}; implicit-label; explicit-label; presentational-role] |
| 3 | `<button aria-label=Save></button>` / `aria-labelledby` / `title=Save` | P aria-label / aria-labelledby / non-empty-title |
| 4 | `<button role=presentation></button>` | V, presentational-role={"messageKey":"focusable","role":"button"} |
| 5 | `<button role=presentation disabled></button>` | P any[presentational-role={"role":"presentation"}] |
| 6 | `<button>   </button>`, `<button aria-label=" "></button>` | V |
| 7 | `<button><span style=display:none>Save</span></button>`, `visibility:hidden`, `aria-hidden=true` span | V each |
| 8 | `<button><span style="position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0)">Save</span></button>` | P (visually hidden text counts) |
| 9 | `<button><img src=a.png alt=Save></button>`, `<button><svg role=img><title>Save</title></svg></button>` | P |
| 10 | `<button><span id=h></span></button>`, shadow text `Save` | P |
| 11 | `<style>.c::before{content:'Go'}</style><button class=c></button>` | V (generated content ignored) |
| 12 | `<label for=b>Save</label><button id=b></button>` | P any[explicit-label={"explicitLabel":"Save"} rel=[["label"]]] |
| 13 | `<label>Save <button></button></label>` | P any[implicit-label={"implicitLabel":"Save"}] |
| 14 | `<button title="">`, `<button title="  ">` | V non-empty-title={"messageKey":"emptyAttr"} |
| 15 | `<button role=link></button>`, `<button disabled></button>` | V |
| 16 | `<button hidden></button>`, `<div aria-hidden=true><button></button></div>`, `<input type=button>` | N/A |

## input-button-name

- Tags: `cat.name-role-value, wcag2a, wcag412, section508, section508.22.a, TTv5, TT5.c,
  EN-301-549, EN-9.4.1.2, ACT, RGAAv4, RGAA-11.9.1`
- Impact critical. Enabled. WCAG 4.1.2. ACT `97a4e1`.
- Applicability: rendered, non-aria-hidden `<input>` whose `type` attribute is exactly `button`,
  `submit` or `reset` (lower case; `type=BUTTON` is N/A). Role and `disabled` do not matter.
  `type=image` is not covered (another rule).
- Checks any: `non-empty-if-present`, `non-empty-value`, `aria-label`, `aria-labelledby`,
  `non-empty-title`, `implicit-label`, `explicit-label`, `presentational-role`.
  - `non-empty-if-present`: passes when the `value` attribute is absent and the type supplies a
    default label (submit, reset); fails for `type=button` without value and whenever `value` is
    present but empty/whitespace. Failure data was null, except a whitespace-only value on a reset
    button gave `{messageKey:"has-label"}` (ambiguous, recorded as is).
  - `non-empty-value`: passes when `value` is non-empty after trimming; fail data
    `{messageKey:"noAttr"}` or `{messageKey:"emptyAttr"}`.

| # | Input | Outcome |
|---|---|---|
| 1 | `<input type=button value=Go>` | P any[non-empty-value] |
| 2 | `<input type=button>` | V imp=critical any[non-empty-if-present; non-empty-value={"messageKey":"noAttr"}; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}; implicit-label; explicit-label; presentational-role] |
| 3 | `<input type=submit>`, `<input type=reset>` | P any[non-empty-if-present] |
| 4 | `<input type=submit value="">` | V, non-empty-value={"messageKey":"emptyAttr"} |
| 5 | `<input type=reset value=" ">` | V, non-empty-if-present={"messageKey":"has-label"}; non-empty-value emptyAttr |
| 6 | `<input type=button aria-label=Go>`, `title=Go`, `aria-labelledby=l` | P |
| 7 | `<input type=button role=presentation>` | V presentational-role={"messageKey":"focusable","role":"button"} |
| 8 | `<label for=b>Go</label><input type=button id=b>` | P explicit-label={"explicitLabel":"Go"} |
| 9 | `<input type=BUTTON>` | N/A |
| 10 | `<input type=button hidden>`, `style=display:none`, `<input type=image src=a.png>` | N/A |
| 11 | `<input type=button role=link>`, `<input type=button disabled>` | V |

## link-name

- Tags: `cat.name-role-value, wcag2a, wcag244, wcag412, section508, section508.22.a, TTv5,
  TT6.a, EN-301-549, EN-9.2.4.4, EN-9.4.1.2, ACT, RGAAv4, RGAA-6.2.1`
- Impact serious. Enabled. WCAG 2.4.4, 4.1.2. ACT `c487ae`.
- Applicability: rendered `<a>` elements **with an `href` attribute**, not aria-hidden (an
  `aria-hidden=true` link is N/A even if focusable; that case is aria-hidden-focus's). Explicit
  role does not matter (`role=button`, `role=presentation` still checked). `<a>` without href,
  `<area>`, and `role=link` on other elements are N/A.
- Checks any: `has-visible-text`, `aria-label`, `aria-labelledby`, `non-empty-title`;
  none: `focusable-no-name` (fails when the element is in the sequential focus order and has no
  accessible name; a `tabindex=-1` link does not fail it).
- Outcome: V (serious) if all any-checks fail or focusable-no-name fails; P otherwise.

| # | Input | Outcome |
|---|---|---|
| 1 | `<a href=#>Home</a>` | P any[has-visible-text] none[focusable-no-name] |
| 2 | `<a href=#></a>` | V imp=serious any[has-visible-text; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}] none[focusable-no-name] |
| 3 | `<a></a>`, `<a name=x></a>`, `<span role=link tabindex=0></span>` | N/A |
| 4 | `<a href=#><img src=a.png alt=Home></a>` / `alt=""` | P / V |
| 5 | `<a href=# aria-label=Home>`, `title=Home`, `aria-labelledby=l` | P |
| 6 | `<a href=# role=button></a>` | V |
| 7 | `<a href=# role=none tabindex=-1></a>` | V any[…] with no none-check listed |
| 8 | `<a href=#><span style="position:absolute;left:-9999px">Home</span></a>` | P |
| 9 | `<a href=#> &nbsp; </a>` | V |
| 10 | `<a href=#><svg></svg></a>` / `<svg role=img aria-label=Home>` | V / P |
| 11 | `<a href=#><span style=display:none>Home</span></a>`, `<span aria-hidden=true>X</span>` | V |
| 12 | `<a href=#><span id=h></span></a>`, shadow text `Home` | P |
| 13 | `<div id=h></div>`, shadow `<a href=#></a>` | V [["#h","a"]] |
| 14 | `<a href=# hidden></a>`, `<a href=# aria-hidden=true></a>` | N/A |
| 15 | `<map name=m><area href=# shape=rect coords=0,0,5,5></map><img usemap=#m src=a.png alt=x>` | N/A |

## summary-name

- Tags: `cat.name-role-value, wcag2a, wcag412, section508, section508.22.a, TTv5, TT6.a,
  EN-301-549, EN-9.4.1.2`
- Impact serious. Enabled. WCAG 4.1.2. No ACT id.
- Applicability: a `<summary>` that is the first `summary` child of a rendered `<details>`
  (later summaries and a summary outside details are N/A); any role attribute.
- Checks any: `has-visible-text`, `aria-label`, `aria-labelledby`, `non-empty-title`.

| # | Input | Outcome |
|---|---|---|
| 1 | `<details><summary>More</summary>x</details>` | P any[has-visible-text] |
| 2 | `<details><summary></summary>x</details>` | V imp=serious any[has-visible-text; aria-label; aria-labelledby; non-empty-title={"messageKey":"noAttr"}] |
| 3 | `<summary aria-label=More>` / `title=More` inside details | P |
| 4 | `<details><summary>A</summary><summary></summary>x</details>` | P first only |
| 5 | `<summary></summary>` outside details | N/A |
| 6 | `<details><summary role=none></summary>x</details>`, `role=button` | V |
| 7 | `<details hidden><summary></summary>x</details>` | N/A |
| 8 | `<details><summary><h2 style=display:none>More</h2></summary>x</details>` | V |

## Deviations
- AccName 1.2 includes CSS generated content in name from content; axe ignores it (button case
  11).
- ACT 97a4e1 applies to elements whose semantic role is button; axe button-name checks
  `<button>` elements by tag (including `role=link`/`role=presentation` ones) and leaves
  `role=button` on other elements to aria-command-name. ACT c487ae similarly covers any
  `role=link`; axe link-name covers only `a[href]`.
- `input-button-name` matches `type` case-sensitively; HTML treats it case-insensitively.

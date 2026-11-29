# aria-roles, aria-deprecated-role, aria-roledescription, aria-braille-equivalent

Notation: rules-aria-00-conventions.md.

## aria-roles

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: critical. Enabled. WCAG 4.1.2. ACT `674b10` (role attribute has valid value).

### Applicability
Rendered, not aria-hidden elements whose `role` attribute contains at least one non-whitespace
token. `role=""` and `role="  "` are N/A.

### Checks (all in `none`)
| Check | Fails when | data |
|---|---|---|
| `invalidrole` | **every** token is unknown (not a concrete role nor an abstract role) | array of all tokens, original case |
| `abstractrole` | any token names an abstract WAI-ARIA role, whatever the other tokens are | array of the abstract tokens |
| `unsupportedrole` | the role is marked unsupported in the standards data | never fired by default |

A role attribute with one valid concrete token passes even when other tokens are unknown
(`"foo button"`, `"button foo"`). Tokens compare ASCII case-insensitively and split on any ASCII
whitespace including tab and newline. The set of known concrete and abstract roles is in
rules-aria-tables-roles.md §3; notably `generic`, `doc-pageheader`, `doc-pagefooter`,
`associationlist*`, `label`, `legend`, `details`, `summary`, `frame`, `iframe`, `password` and
`disclosure` are invalid, while `image`, `text`, `sectionheader`, `sectionfooter`, `comment`,
`mark`, `suggestion`, `graphics-*` and the DPUB roles are valid.

### Outcome
V (critical) if any none-check fails; else P.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=button>a</div>` | P none[invalidrole; abstractrole; unsupportedrole] |
| 2 | `<div role=foo>a</div>` | V imp=critical none[invalidrole=["foo"]] |
| 3 | `<div role=widget>a</div>` | V none[abstractrole=["widget"]] |
| 3b | `"widget button"`, `"button widget"`, `"foo widget"` | V abstractrole ["widget"] each (no invalidrole: an abstract token is known) |
| 4 | `<div role="foo bar">c</div>` / `"foo button"` / `"button foo"` | V invalidrole ["foo","bar"] / P / P |
| 5 | `<div role=BUTTON>a</div>`, `<div role="\tbutton\n">a</div>` | P |
| 6 | `<div role="">a</div>`, `<div role="  ">b</div>` | N/A |
| 7 | `<div role=foo hidden>a</div>`, `<div aria-hidden=true><span role=foo>b</span></div>` | N/A |
| 8 | `<div role=generic>x</div>` | V invalidrole ["generic"] |
| 9 | `<div role=doc-pagefooter>x</div>` | V invalidrole |
| 10 | `<div role=directory>c</div>`, `<div role=image>d</div>`, `<div role=suggestion>g</div>` | P |
| 11 | `<div id=h></div>`, shadow `<span role=bogus>a</span>` | V [["#h","span"]] invalidrole ["bogus"] |

### Deviations
- ACT 674b10 fails an element only if no token is a valid non-abstract role; axe matches that for
  unknown tokens but fails any abstract token even next to a valid role (case 3b). ARIA 1.2 defines
  `generic` as a role; axe reports it invalid when authored. DPUB-ARIA 1.1 defines
  `doc-pageheader`/`doc-pagefooter`; axe reports them invalid.

## aria-deprecated-role

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: minor. Enabled. WCAG 4.1.2. ACT `674b10`.

### Applicability and check
Rendered, non-aria-hidden elements with a role attribute. Check `deprecatedrole` (none) fails
when the effective role (the first known token; case-insensitive) is a deprecated role:
`directory`, `doc-biblioentry`, `doc-endnote`. data: that role name as a **string**, lower-case.
If an earlier known token wins (`"list directory"`), it passes; an unknown first token is skipped
(`"foo directory"` fails).

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=directory>a</div>` | V imp=minor none[deprecatedrole="directory"] |
| 2 | `<div role=list><div role=doc-biblioentry>a</div><div role=doc-endnote>b</div></div>` | V both, data "doc-biblioentry" / "doc-endnote"; P list |
| 3 | `<div role=list><div role=listitem>a</div></div>` | P both none[deprecatedrole] |
| 4 | `<div role="list directory">a</div>` / `<div role="foo directory">b</div>` | P / V "directory" |
| 5 | `<div role=directory hidden>a</div>` | N/A |
| 6 | `<div role=DIRECTORY>a</div>` | V "directory" |
| 7 | `<div role=doc-pullquote>`, `doc-errata`, `doc-subtitle` | P |

Deviation: WAI-ARIA 1.2 deprecates `directory`; DPUB-ARIA 1.1 deprecates `doc-biblioentry`
and `doc-endnote`. ARIA 1.2 does not deprecate other roles; matches.

## aria-roledescription (deprecated rule)

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, deprecated`
- Impact: serious. **Disabled by default** (runs when named in `runOnly`). WCAG 4.1.2. No ACT id.

### Applicability
Rendered, non-aria-hidden elements with an `aria-roledescription` attribute (any value,
including empty).

### Check `aria-roledescription` (any)
Option `supportedRoles` (public check-options doc; default `button, img, checkbox, radio,
combobox, menuitemcheckbox, menuitemradio`).
- Effective role (explicit, or implicit from tables-elements) is in `supportedRoles`: pass.
  Implicit roles count: `<button>`, `<img alt=x>`, `<select>` (combobox), `<input type=checkbox>`,
  `<summary>` (button) pass.
- Any other role: incomplete.
- No role (generic div/span, `<p>`, `role=presentation`, `role=generic`, DPUB roles on div):
  fail.
data: always null.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<button aria-roledescription=x>a</button>` | P any[aria-roledescription] |
| 2 | `<div aria-roledescription=x>a</div>` | V imp=serious any[aria-roledescription] |
| 3 | `<div role=img aria-label=i aria-roledescription=z></div>` | P |
| 4 | `<div role=region aria-label=r aria-roledescription=x>a</div>` | I imp=serious |
| 5 | `<span role=presentation aria-roledescription=x>a</span>` | V |
| 6 | `<h1 …>`, `<a href=# …>`, `<li …>` with `aria-roledescription=x` | I each |
| 7 | `<div role=region aria-label=r aria-roledescription="">a</div>` | I (empty value still selected) |
| 8 | `<button hidden aria-roledescription=x>b</button>` | N/A |
| 9 | `<p aria-roledescription=x>x</p>` / `<div role=paragraph …>` | V / I |

## aria-braille-equivalent

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2`
- Impact: serious. Enabled. WCAG 4.1.2. No ACT id. Only "needs review" results are produced.

### Applicability
Rendered, non-aria-hidden elements with an `aria-braillelabel` or `aria-brailleroledescription`
attribute.

### Checks (all)
| Check | Incomplete when | data |
|---|---|---|
| `braille-label-equivalent` | `aria-braillelabel` is non-empty after trimming and the element's accessible name is empty or whitespace | null |
| `braille-roledescription-equivalent` | `aria-brailleroledescription` is non-empty after trimming and `aria-roledescription` is absent (`{messageKey:"noRoleDescription"}`) or empty (`{messageKey:"emptyRoleDescription"}`) | as shown |

An empty or whitespace-only braille attribute passes. Accessible name is computed per AccName
(content counts, even for a plain div; img alt counts).

### Outcome
I (serious) if either check is incomplete; P otherwise.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<button aria-braillelabel=bt>Save</button>` | P all[braille-roledescription-equivalent; braille-label-equivalent] |
| 2 | `<button aria-braillelabel=bt></button>` | I imp=serious all[braille-label-equivalent] |
| 3 | `<div role=region aria-label=r aria-roledescription=slide aria-brailleroledescription=sld>a</div>` | P |
| 4 | same without `aria-roledescription` | I all[braille-roledescription-equivalent={"messageKey":"noRoleDescription"}] |
| 5 | same with `aria-roledescription=""` | I {"messageKey":"emptyRoleDescription"} |
| 6 | `<button aria-braillelabel=""></button>` | P |
| 7 | `<button aria-braillelabel=bt hidden></button>` | N/A |
| 8 | `<button aria-braillelabel=bt aria-label="  "></button>` | I braille-label-equivalent |
| 9 | `<button aria-braillelabel=bt aria-brailleroledescription=x>a</button>` | I noRoleDescription |
| 10 | `<div aria-braillelabel=bt>text</div>` | P |
| 11 | brailleroledescription `"  "` with roledescription `slide` | P |

Standard basis: WAI-ARIA 1.3 draft says authors must not use `aria-braillelabel` without an
accessible name and must not use `aria-brailleroledescription` without a non-empty
`aria-roledescription`.

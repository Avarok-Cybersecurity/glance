# aria-prohibited-attr and aria-required-attr

Notation: rules-aria-00-conventions.md.

## aria-prohibited-attr

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: serious. Enabled. WCAG 4.1.2. ACT `5c01ea`.

### Applicability
Rendered elements, not in an aria-hidden subtree, with at least one `aria-*` attribute
(including shadow-DOM elements). Hidden elements are N/A (case 13).

### Prohibited set
Only `aria-label` and `aria-labelledby` were ever reported (a sweep of 53 ARIA attributes on 130
roles and 95 HTML element forms). They are prohibited when the deciding role is one that WAI-ARIA
1.2 marks "naming prohibited", plus a few ARIA 1.3 roles:

`caption, code, deletion, emphasis, generic, insertion, mark, none, paragraph, presentation,
strong, subscript, suggestion, superscript`; these HTML elements when they have no role
attribute: a (without href), abbr, b, bdi, caption, cite, code, data, dd, del, div, em,
figcaption, i, ins, kbd, label, legend, mark, p, pre, q, rt, s, samp, small, span, strong, sub,
sup, time, u, var; and any `div` carrying a DPUB `doc-*` role. (`dd` is flagged here although
aria-allowed-attr treats it as role definition.)

Observed further (black-box: conformance/cases/aria-prohibited-attr/90-unknown-elements.html,
91-svg-mathml.html, 92-area-slot.html):
- `bdo`, and `area` without `href`, are prohibited like `a` without `href`.
- An HTML element outside the HTML standard that is not a custom element is prohibited, as a
  `div` is: `acronym`, `big`, `blink`, `center`, `dir`, `font`, `isindex`, `keygen`, `listing`,
  `marquee`, `menuitem`, `bgsound`, `multicol`, `nextid`, `nobr`, `rb`, `rtc`, `spacer`,
  `strike`, `tt`, `xmp`, `<foo>`. `applet`, `basefont`, `frame`, `frameset`, `image`, `noembed`
  and `noframes` are not, and a custom element (`<my-el>`) is not.
- SVG and MathML elements without a role attribute are prohibited unless they have a native
  role: the `svg` root, `title`, `a` with `href` (`xlink:href` does not count) and the `math`
  root are not; `g`, `rect`, `circle`, `text`, `tspan`, `desc`, `use`, `image`, `foreignObject`,
  unknown SVG elements, `mi` and `mrow` are. `nodeName` in the data is lower case
  (`foreignobject`).
- `visibleLabel*` (and with it the review outcome) needs every element `aria-labelledby` names
  to be visible: one target hidden by `hidden`, `aria-hidden`, `display:none` or
  `visibility:hidden` makes the attribute count as no label, so the key is `noRole*`/`hasRole*`
  and the outcome a violation unless the element has content (black-box:
  conformance/cases/aria-prohibited-attr/93-hidden-label-targets.html). Missing ids are ignored.
- `<slot>` is never applicable, whatever its `display`; this holds for every rule built on the
  shared ARIA-attribute selection (aria-allowed-attr, aria-conditional-attr, aria-valid-attr,
  aria-valid-attr-value, aria-prohibited-attr).

The **deciding role** is the explicit role token when one is present, even when presentational
conflict resolution later discards it (a focusable `<button role=none>` and
`<img alt="" role=none>` are still judged as `none`, cases 9-10); without a role attribute it is
the implicit role. `aria-braillelabel` and the other globals are never prohibited.

Option `elementsAllowedAriaLabel` (public check-options doc; default `["applet"]`): element names
that, having no role, may carry `aria-label`/`aria-labelledby` (case 14).

### Check `aria-prohibited-attr` (none)
data: `{role, nodeName, messageKey, prohibited: [attr, ...]}`

- `role`: the role after conflict resolution, or `null` when that is generic/none/absent (or a
  DPUB role on a div). It can be a non-prohibiting role such as `"button"` (case 9).
- `nodeName`: lower-case tag name.
- `prohibited`: the prohibited attributes present, `aria-label` before `aria-labelledby`.
- `messageKey`: `noRoleSingular`/`noRolePlural` when `role` is null, `hasRoleSingular`/
  `hasRolePlural` otherwise, `visibleLabelSingular`/`visibleLabelPlural` when `aria-labelledby`
  is among the prohibited attributes and resolves to at least one element, `unresolvedLabel` when
  `aria-labelledby` is present and resolves to nothing.

### Outcome
1. No prohibited attribute present, or the attribute value is empty or whitespace only: P.
2. `aria-labelledby` present (resolving or not): I.
3. Only `aria-label`: I if the element has non-empty text content that is rendered (text in an
   open shadow root counts), V if it has none (empty, whitespace only, or only hidden text).
Impact serious for both V and I.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div aria-label=x>a</div>` | I div imp=serious none[aria-prohibited-attr={"role":null,"nodeName":"div","messageKey":"noRoleSingular","prohibited":["aria-label"]}] |
| 2 | `<div aria-label=x></div>` | V, same data |
| 3 | `<span aria-label=x aria-labelledby=zz></span><p id=zz>z</p>` | I {"role":null,"nodeName":"span","messageKey":"visibleLabelPlural","prohibited":["aria-label","aria-labelledby"]} |
| 4 | `<div aria-label=""></div><div aria-label="  ">a</div>` | P both |
| 5 | `<div aria-labelledby=nope></div>` | I messageKey "unresolvedLabel", prohibited ["aria-labelledby"] |
| 6 | `<div aria-labelledby=zz></div><p id=zz></p>` | I visibleLabelSingular (target exists, even if empty) |
| 7 | `<div aria-label=x><span style=display:none>a</span></div>` | V |
| 8 | `<div role=paragraph aria-label=x></div>` | V {"role":"paragraph",…,"messageKey":"hasRoleSingular"} |
| 9 | `<button role=none aria-label=x>a</button>` | I {"role":"button","nodeName":"button","messageKey":"hasRoleSingular","prohibited":["aria-label"]} |
| 10 | `<img src=a.png alt="" role=none aria-label=x>` | V {"role":"img",…}; without `role=none` the same img passes |
| 11 | `<div role=doc-pagebreak aria-label=x></div>` | V role null; `<section role=doc-abstract aria-label=x></section>` passes |
| 12 | `<div id=h aria-label=x></div>` setup: shadow content `hello` | I |
| 13 | `<div aria-label=x style=visibility:hidden>a</div>` | N/A |
| 14 | case 1 with options `{"checks":{"aria-prohibited-attr":{"options":{"elementsAllowedAriaLabel":["div"]}}}}` | P |
| 15 | `<div role="none button" aria-label=x></div>` | V role null (first token decides) |
| 16 | `<div aria-braillelabel=x></div>`, `<div aria-describedby=zz>a</div>` | P |

### Deviations
- ACT 5c01ea treats a prohibited attribute as failed regardless of content; axe downgrades to
  incomplete whenever the element has text or uses `aria-labelledby`.
- WAI-ARIA 1.2 resolves presentational conflicts before applying role rules; axe judges the
  explicit `none`/`presentation` token instead (cases 9-10).

## aria-required-attr

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: critical. Enabled. WCAG 4.1.2. ACT `4e8ab6`.

### Applicability
Rendered, not aria-hidden elements that have a `role` attribute. Elements without a role
attribute are N/A even when their implicit role has required states (`<input type=checkbox>`,
`<hr>`, `<h2>`, `<input type=range>` are all N/A).

### Check `aria-required-attr` (all)
Fails when an attribute required for the effective role (table: rules-aria-tables-roles.md §2)
is missing or has an empty value. data: array of missing attribute names in table order.
Required states that a native element supplies are treated as present:
`<input type=checkbox role=switch>` passes without `aria-checked`. `<input role=combobox>` and
`<select role=combobox>` still need `aria-expanded` and `aria-controls`.

Conditional requirements observed:
- `combobox`: `aria-expanded` always; `aria-controls` only when `aria-expanded="true"`.
- `separator`: `aria-valuenow` only when the separator is focusable (`tabindex`).

### Outcome
V (critical) if any required attribute is missing; otherwise P.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=checkbox>x</div>` | V imp=critical all[aria-required-attr=["aria-checked"]] |
| 2 | `<div role=checkbox aria-checked="">x</div>` and bare `aria-checked` | V ["aria-checked"] |
| 3 | `<div role=combobox>x</div>` | V ["aria-expanded","aria-controls"] |
| 4 | `<div role=combobox aria-expanded=false>x</div>` | P |
| 5 | `<div role=combobox aria-expanded=true>x</div>` | V ["aria-controls"] |
| 6 | `<div role=heading>x</div>` / with `aria-level=2` | V ["aria-level"] / P |
| 7 | `<div role=slider>x</div>` / with `aria-valuenow=1` | V ["aria-valuenow"] / P |
| 8 | `<div role=scrollbar>x</div>` | V ["aria-valuenow"] (aria-controls not required) |
| 9 | `<div role=separator>x</div>` / with `tabindex=0` | P / V ["aria-valuenow"] |
| 10 | `<div role=meter aria-valuenow="">x</div>` | V ["aria-valuenow"] |
| 11 | `<input type=checkbox aria-label=a>`, `<hr>`, `<h2>x</h2>` | N/A |
| 12 | `<input role=switch type=checkbox aria-label=a>` | P |
| 13 | `<input role=combobox aria-label=a>` | V ["aria-expanded","aria-controls"] |
| 14 | `<div role=option>`, `<div role=spinbutton>`, `<div role=tab>` | P |

### Deviations from WAI-ARIA 1.2 / ACT 4e8ab6
- `scrollbar` requires `aria-controls` and `aria-valuenow` in WAI-ARIA 1.2; axe requires only
  `aria-valuenow`.
- `combobox` requires `aria-controls` in WAI-ARIA 1.2 regardless of expansion; axe only when
  expanded. ACT 4e8ab6 also allows an implicit value or native equivalent; axe matches that for a
  native checkbox with role switch but not for `select`/`input` given role combobox.
- ACT 4e8ab6 also covers implicit roles; axe only examines elements with a role attribute.

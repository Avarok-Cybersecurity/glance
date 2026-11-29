# aria-valid-attr and aria-valid-attr-value

Notation: rules-aria-00-conventions.md.

## aria-valid-attr

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: critical. Enabled. WCAG 4.1.2. ACT `5f99a7` (ARIA attribute is defined in WAI-ARIA).

### Applicability
Rendered, not aria-hidden elements (HTML, SVG, inside shadow roots) with at least one attribute
whose name begins with `aria-`. `data-aria-x` is not such an attribute (N/A).

### Check `aria-valid-attr` (any)
Fails when an attribute name beginning with `aria-` is not in the known attribute list
(tables-values §1: the WAI-ARIA 1.2 states and properties plus the ARIA 1.3 additions
`aria-braillelabel`, `aria-brailleroledescription`, `aria-colindextext`, `aria-rowindextext`,
`aria-description`, `aria-actions`; deprecated `aria-grabbed`/`aria-dropeffect` are known).
data: array of the unknown attribute names, in attribute order, exactly as stored on the element
(the HTML parser lower-cases names; an attribute created with `setAttributeNS` keeps its case and
is unknown, case 10). `aria-` alone is unknown.

Option: an array of attribute names to accept as valid (case 5).

### Outcome
V (critical) when any unknown name is present; else P.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div aria-label=x>a</div>` | P any[aria-valid-attr] |
| 2 | `<div aria-lable=x aria-foo=1>a</div>` | V imp=critical any[aria-valid-attr=["aria-lable","aria-foo"]] |
| 3 | `<div aria-lable=x hidden>a</div>` | N/A |
| 4 | `<div ARIA-LABELL=x>a</div>` | V ["aria-labell"] |
| 5 | `<div aria-foo=x>a</div>`, options `{"checks":{"aria-valid-attr":{"options":["aria-foo"]}}}` | P |
| 6 | `<svg aria-labeledby=x></svg>` | V ["aria-labeledby"] |
| 7 | `<div aria-=x>a</div>` | V ["aria-"] |
| 8 | `<div aria-grabbed=true aria-braillelabel=x aria-description=y aria-actions=zz>a</div>` | P |
| 9 | `<div aria-hidden=true><span aria-lable=x>a</span></div>` | N/A |
| 10 | `<div id=q>a</div>`, setup `setAttributeNS(null,"aria-Label","x")` | V ["aria-Label"] |
| 11 | `<div id=h></div>`, shadow `<span aria-lable=x>a</span>` | V [["#h","span"]] |
| 12 | `<div data-aria-x=1>a</div>` | N/A |

### Deviations
None observed against ACT 5f99a7. Note that axe accepts the ARIA 1.3 draft names listed above,
which are not in WAI-ARIA 1.2.

## aria-valid-attr-value

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: critical. Enabled. WCAG 4.1.2. ACT `6a7281` (ARIA state or property has valid value).

### Applicability
As aria-valid-attr: rendered, non-aria-hidden elements with an `aria-*` attribute.

### Checks (all three in `all`)
| Check | Decides | data |
|---|---|---|
| `aria-valid-attr-value` | each known attribute's value matches its type (tables-values §1) | V: array of `'name="value"'`; I: `{messageKey, needsReview}` |
| `aria-errormessage` | `aria-errormessage` target is usable, evaluated only when `aria-invalid` is present with a value other than `false` | array of ids, or `{messageKey, values}` |
| `aria-level` | `aria-level` above 6 | null; fails as incomplete |

**aria-valid-attr-value** outcomes per value:
- Value fits its type: pass.
- Empty string on a boolean, tristate, token, token-list, integer or number attribute:
  incomplete, `{messageKey: "empty", needsReview: "<attr name>"}`. Empty is a plain pass for
  string types (`aria-label`, `aria-valuetext`, `aria-placeholder`, `aria-roledescription`,
  `aria-keyshortcuts`, braille attributes, `aria-description`), for ID reference attributes, and
  for `aria-current` and `aria-haspopup` (empty means default).
- `aria-current` with an unknown token: incomplete, `{messageKey:"ariaCurrent",
  needsReview:'aria-current="x"'}`.
- `aria-labelledby` or `aria-describedby` where **no** listed id exists: incomplete,
  `{messageKey:"noId", needsReview:'aria-describedby="nope"'}`. One existing id is enough to pass.
- `aria-controls`, `aria-owns`, `aria-flowto`, `aria-details` where no listed id exists: fail.
  Exception: `aria-controls` on a `combobox` whose `aria-expanded` is `false` passes even when
  the id is missing (case 13).
- `aria-activedescendant`: single id; a list of two ids fails, a missing id fails.
- Any other mismatch: fail, data lists every failing `'name="value"'`.

Value parsing details (black box): no whitespace trimming for booleans, tristates, single tokens
and numbers (`" true "`, `"  3 "`, `" 3 "` fail); token-list attributes (`aria-relevant`,
`aria-dropeffect`) split on whitespace so `"  text  "` passes; integers accept a leading `+` and
leading zeros (`+2`, `01`) but not decimals or exponents; `aria-valuenow` and other numbers accept
decimals and a leading `.` (`.5`, `-3`, `1.5`) but not `1e3`, `Infinity`, `0x10`. Tokens are
ASCII case-insensitive (`TRUE`, `PAGE` pass). Value ranges: see tables-values §1.

Option for the `aria-valid-attr-value` check: an array of attribute names whose values are not
checked (case 9).

**aria-errormessage** (only when `aria-invalid` is present and not `"false"`, so `grammar` and
`spelling` count):
- the value must be a single id; two ids fail with `{messageKey:"unsupported", values:[...]}`;
- the referenced id missing: incomplete with data `["nope"]`;
- the target exists but is hidden: fail `{messageKey:"hidden", values:["e"]}`;
- the target exists and is visible: passes only if the target has `role="alert"`, has an
  `aria-live` attribute, or is also referenced by the element's `aria-describedby`; otherwise it
  fails with data `["e"]`. Passing data is the id array.

**aria-level**: `aria-level` greater than 6 on any role (heading, listitem, native `h2`) gives
incomplete; 1 to 6 pass. Values below 1 are failures of the first check.

### Outcome
V when `aria-valid-attr-value` or `aria-errormessage` fails; I when nothing failed but one check
was incomplete; P otherwise. Impact critical in both V and I.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=checkbox aria-checked=true>a</div>` | P all[aria-valid-attr-value; aria-errormessage; aria-level] |
| 2 | `<div role=checkbox aria-checked=yes>a</div>` | V all[aria-valid-attr-value=["aria-checked=\"yes\""]] |
| 3 | `<div role=checkbox aria-checked=" true ">a</div>` | V |
| 4 | `<div role=checkbox aria-checked="">a</div>` | I all[aria-valid-attr-value={"messageKey":"empty","needsReview":"aria-checked"}] |
| 5 | `<a href=# aria-current=x>a</a>` | I {"messageKey":"ariaCurrent","needsReview":"aria-current=\"x\""} |
| 6 | `<div role=region aria-labelledby=nope>x</div>` | I {"messageKey":"noId","needsReview":"aria-labelledby=\"nope\""} |
| 7 | `<div role=region aria-labelledby="zz nope">x</div><p id=zz>z</p>` | P |
| 8 | `<div aria-owns=nope>x</div>` | V ["aria-owns=\"nope\""] |
| 9 | case 2 with options `{"checks":{"aria-valid-attr-value":{"options":["aria-checked"]}}}` | P |
| 10 | `<div role=heading aria-level=7>a</div>` | I all[aria-level] |
| 11 | `<div role=heading aria-level=0>a</div>` | V ["aria-level=\"0\""] |
| 12 | `<div role=slider aria-valuenow=1e3>a</div>` / `.5` | V / P |
| 13 | `<input role=combobox aria-label=x aria-expanded=false aria-controls=nope>` / `expanded=true` | P / V ["aria-controls=\"nope\""] |
| 14 | `<input aria-label=x aria-invalid=true aria-errormessage=nope>` | I all[aria-errormessage=["nope"]] |
| 15 | `<input aria-label=x aria-invalid=true aria-errormessage=e><p id=e>bad</p>` | V all[aria-errormessage=["e"]] |
| 16 | same with `<p id=e role=alert>` or `aria-live=polite` or `aria-describedby=e` | P aria-errormessage=["e"] |
| 17 | same with `<p id=e style=display:none>` | V {"messageKey":"hidden","values":["e"]} |
| 18 | `aria-errormessage="e f"` with both present | V {"messageKey":"unsupported","values":["e","f"]} |
| 19 | `aria-invalid=false aria-errormessage=nope` | P |
| 20 | `<div id=h></div>`, shadow `<div aria-owns=zz>a</div>`, `zz` in the light DOM | V (ids do not cross the shadow boundary) |
| 21 | `<div role=checkbox aria-checked=yes hidden>a</div>` | N/A |

### Deviations from ACT 6a7281 / WAI-ARIA 1.2
- ACT treats an ID reference to a missing element as valid (the attribute value type is just a
  token list); axe fails it for `aria-controls`, `aria-owns`, `aria-flowto`, `aria-details` and
  `aria-activedescendant`, and sends `aria-labelledby`/`aria-describedby` to review.
- Empty values for enumerated types are "needs review" in axe; ARIA treats an empty value as the
  attribute's default (`undefined`/`false`), which ACT accepts.
- `aria-colspan="0"` fails but `aria-rowspan="0"` passes (HTML allows rowspan 0); `aria-setsize`,
  `aria-colcount`, `aria-rowcount` accept `-1` and `0`.
- `aria-level` > 6 review is an axe addition.

# aria-allowed-attr and aria-conditional-attr

Notation: rules-aria-00-conventions.md.

## aria-allowed-attr

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: critical. Enabled by default. WCAG 4.1.2. ACT `5c01ea` (ARIA state or property is
  permitted).

### Applicability
An element is selected when all hold:
1. it has at least one attribute whose name starts with `aria-` (valid or not; `aria-foo` is
   selected and passes this rule, being left to aria-valid-attr);
2. it is rendered and not inside an `aria-hidden="true"` subtree. An element that itself has
   `aria-hidden="true"` is excluded too (case 14);
3. shadow DOM: elements inside open shadow roots are selected.

### Checks
| Group | Check id | Fails when | data on failure |
|---|---|---|---|
| all | `aria-allowed-attr` | an ARIA attribute present is neither global nor supported by the element's effective role (table: rules-aria-tables-roles.md §1) | `{messageKey: "singular"\|"plural", values: ['name="value"', ...]}` |
| all | `aria-allowed-attr-elm` | an ARIA attribute is placed on an element that may carry none (br, wbr, picture, col, colgroup; tables-elements §2) | `{messageKey: "singular"\|"plural", nodeName, values: 'name="value"'}` (a string, not an array) |
| all | `aria-no-deprecated-attr` | `aria-grabbed` or `aria-dropeffect` is present | array of the deprecated attribute names; result is **incomplete**, not violation |
| none | `aria-unsupported-attr` | an attribute the standards data marks unsupported is present | no attribute is marked unsupported by default, so it never fired |

`values` items are the attribute rendered as `name="value"` with the value verbatim (an empty
value shows as `aria-checked=""`). `messageKey` is `plural` when more than one attribute is
listed.

Options: the `aria-allowed-attr` check accepts an object mapping a role to extra attributes to
allow, e.g. `{"link": ["aria-checked"]}` (case 15). The public check-options doc notes that an
older `validTreeRowAttrs` option was removed in favour of aria-conditional-attr.

### Role used
The effective role (conventions file). An unknown role (`role="foo"`) or `role="generic"`
leaves only the global attributes allowed (case 7). `role="presentation"`/`"none"` also allows
only the globals (case 6). Elements without a role attribute use their implicit role as given in
rules-aria-tables-elements.md §1 (for example an `<input type=email>` is a textbox, so
`aria-expanded` fails, case 12).

Custom elements (**obs**, differential cases `aria-allowed-attr/41-internals-role`,
`42-custom-element-no-role`): an element with a valid custom-element name, defined or not, that
has no role attribute and no ElementInternals role makes a non-global attribute **incomplete**,
not a violation; the `aria-allowed-attr` check's data is then `{values: ['name="value"', ...]}`
with no `messageKey`. A `role` attribute on it, or an internals role the page exposes
(`api-frames.md` § externalAPIs), is the effective role as usual (`aria-checked` on an internals
`button` is a violation, `aria-pressed` passes).

### Outcome
- V when `aria-allowed-attr` or `aria-allowed-attr-elm` fails (impact critical).
- I when only `aria-no-deprecated-attr` fails (impact critical reported).
- P otherwise; the pass lists all four checks.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<button aria-pressed="true">a</button>` | P button all[aria-allowed-attr; aria-allowed-attr-elm; aria-no-deprecated-attr] none[aria-unsupported-attr] |
| 2 | `<div role=link tabindex=0 aria-checked=true aria-selected=true>a</div>` | V div imp=critical all[aria-allowed-attr={"messageKey":"plural","values":["aria-checked=\"true\"","aria-selected=\"true\""]}] |
| 3 | `<div aria-label=x aria-busy=true>a</div>` | P (globals) |
| 4 | `<div>a</div>` | N/A |
| 5 | `<div role=link style="display:none" aria-checked=true>a</div>` | N/A |
| 6 | `<span role=presentation aria-checked=true>a</span>` | V span all[aria-allowed-attr={"messageKey":"singular","values":["aria-checked=\"true\""]}] |
| 7 | `<div role=foo aria-checked=true>a</div>` | V, same data as 6 |
| 8 | `<div aria-hidden=true><div role=link aria-checked=true>a</div></div>` | N/A |
| 9 | `<div role=LINK aria-checked=true>a</div>` | V (role matched case-insensitively) |
| 10 | `<div role=link aria-checked="">a</div>` | V values ["aria-checked=\"\""] |
| 11 | `<div aria-grabbed=true>a</div>` | I div imp=critical all[aria-no-deprecated-attr=["aria-grabbed"]] |
| 12 | `<input type=email aria-expanded=true aria-label=x>` | V values ["aria-expanded=\"true\""] |
| 13 | `<p>a<br aria-label=x>b</p>` | V br all[aria-allowed-attr-elm={"messageKey":"singular","nodeName":"br","values":"aria-label=\"x\""}] |
| 14 | `<span role=presentation aria-hidden=true>a</span>` | N/A |
| 15 | case 7 input with role link, options `{"checks":{"aria-allowed-attr":{"options":{"link":["aria-checked"]}}}}` | P |
| 16 | `<div id=host></div>` setup: shadow root `<div role=link aria-checked=true>a</div>` | V target [["#host","div[role=\"link\"]"]] |
| 17 | `<button aria-checked=true>a</button><button role=switch aria-checked=true>a</button>` | V first button; P switch |
| 18 | `<h1 aria-expanded=true>a</h1>` | P (see deviations) |
| 19 | `<input type=hidden aria-label=x>` | N/A (not rendered) |
| 20 | `<div aria-foo=x>a</div>` | P (unknown names are not this rule's concern) |

### Deviations from WAI-ARIA 1.2 / ACT 5c01ea
- `aria-expanded` is accepted on `heading` (and on many landmark/structure roles: alert, banner,
  article, figure, img, list, listitem, main, navigation, region, tabpanel, term, tooltip, …;
  full list in tables-roles §1). WAI-ARIA 1.2 lists it only on application, button, checkbox,
  combobox, gridcell, link, listbox, menuitem*, row, rowheader/columnheader, switch, tab,
  treeitem.
- DPUB `doc-*` roles only receive the globals, even those whose ARIA superclass supports more
  (for example `doc-backlink`, a link subclass, does not accept `aria-expanded`).
- `aria-colindextext` and `aria-rowindextext` (ARIA 1.3) are accepted on every role, and on
  br/wbr/picture, i.e. axe treats them as global.
- Deprecated attributes become incomplete rather than violation; ACT 5c01ea treats
  deprecated-but-permitted attributes as passed.

## aria-conditional-attr

- Tags: `cat.aria, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-7.1.1`
- Impact: serious. Enabled. WCAG 4.1.2. ACT `5c01ea`.

### Applicability
Same selection as aria-allowed-attr: rendered elements, not aria-hidden, with at least one
`aria-*` attribute (case 8: a div with only `aria-label` is selected and passes).

### Check `aria-conditional-attr` (all)
Two conditions are evaluated; the first one that applies decides.

1. **Native checkbox or radio.** For `<input type=checkbox>` (including one with
   `role="switch"`, which passes, case 10) and `<input type=radio>`: if `aria-checked` is present
   and its value is one of `true`, `false`, `mixed` (ASCII case-insensitive), it must agree with
   the native state. The native state is `"mixed"` when the `indeterminate` IDL property is true,
   otherwise `"true"`/`"false"` from `checked`. Disagreement fails with data
   `{messageKey: "checkbox"|"radio", checkState: "<native state>"}`. Values outside the three
   tokens (empty, `foo`) are ignored by this check.
2. **Row in a table or grid.** For an element with role `row` whose nearest ancestor with role
   `table`, `grid` or `treegrid` (found by DOM ancestry, crossing `rowgroup`; `aria-owns` is not
   followed, case 12) is `table` or `grid`: any of the attributes in the option
   `invalidTableRowAttrs` (default `aria-posinset, aria-setsize, aria-expanded, aria-level`)
   fails. data `{messageKey: "rowSingular"|"rowPlural", invalidAttrs: [...], ownerRole}` with
   `invalidAttrs` in option order. A row inside `treegrid` passes; a row with no owning
   table passes.

### Outcome
V (serious) when the check fails; otherwise P. No incomplete outcome observed.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<input type=checkbox checked aria-checked=true aria-label=x>` | P all[aria-conditional-attr] |
| 2 | `<input type=checkbox aria-checked=true aria-label=x>` | V imp=serious all[aria-conditional-attr={"messageKey":"checkbox","checkState":"false"}] |
| 3 | `<input type=checkbox aria-checked=mixed aria-label=x>` | V checkState "false" |
| 4 | same as 3, setup sets `indeterminate=true` | P |
| 5 | `<input type=checkbox aria-checked=true …>` with `indeterminate=true` | V checkState "mixed" |
| 6 | `<input type=checkbox checked aria-checked=TRUE aria-label=x>` | P (case-insensitive) |
| 7 | `<input type=checkbox aria-checked=foo aria-label=x>` and `aria-checked=""` | P |
| 8 | `<div aria-label=x>a</div>` | P |
| 9 | `<input type=radio aria-checked=true aria-label=x>` | V {"messageKey":"radio","checkState":"false"} |
| 10 | `<input type=checkbox role=switch aria-checked=true aria-label=x>` | P |
| 11 | `<div role=table><div role=row aria-expanded=true aria-level=1 aria-posinset=1 aria-setsize=2><div role=cell>a</div></div></div>` | V {"messageKey":"rowPlural","invalidAttrs":["aria-posinset","aria-setsize","aria-expanded","aria-level"],"ownerRole":"table"} |
| 12 | `<div role=table aria-owns=r></div><div id=r role=row aria-level=1>…</div>` | P (both) |
| 13 | same row as 11 inside `role=treegrid` | P |
| 14 | `<div role=grid><div role=row aria-expanded=true>…</div></div>` | V {"messageKey":"rowSingular","invalidAttrs":["aria-expanded"],"ownerRole":"grid"} |
| 15 | `<table><tr aria-level=1><td>a</td></tr></table>` | V ownerRole "table" |
| 16 | `<div role=table><div role=rowgroup><div role=row aria-posinset=1>…</div></div></div>` | V invalidAttrs ["aria-posinset"] |
| 17 | `<div role=table><div role=row aria-selected=true aria-rowindex=1>…</div></div>` | P |
| 18 | `<input type=checkbox aria-checked=true aria-label=x hidden>` | N/A |

### Deviations
- WAI-ARIA 1.2 permits `aria-expanded`, `aria-level`, `aria-posinset`, `aria-setsize` on `row`
  without regard to container and only says they apply in a treegrid; axe fails them in `table`
  and `grid`. `aria-selected` on a row in a plain `table` passes, though ARIA restricts selection
  to grid/treegrid.
- The ACT rule does not compare `aria-checked` with native state; this comparison comes from the
  html-aria rule that authors must not set `aria-checked` on a native checkbox/radio in conflict
  with its state.

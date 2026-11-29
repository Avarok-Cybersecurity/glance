# aria-required-children and aria-required-parent

Notation: rules-aria-00-conventions.md. Context tables: rules-aria-tables-values.md §2.

## Ownership model (shared by both rules)

"Owned" elements of X are found by walking X's DOM children (including slotted content and an
open shadow root's tree when X is a host) and the elements listed in X's `aria-owns`:
- a child that is generic or has no role of its own (div, span, `role=none`/`presentation`
  without global ARIA attributes or focusability, `<p>`) is transparent: the walk continues into
  its children;
- a child with a role, or an element that is focusable or has a global ARIA attribute, is an
  owned element and stops the walk;
- hidden and aria-hidden elements are skipped (but see "hidden children" below).

## aria-required-children

- Tags: `cat.aria, wcag2a, wcag131, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-9.3.1`
- Impact: critical. Enabled. WCAG 1.3.1. ACT `bc4a75` (ARIA required owned elements) and
  `ff89c9` (ARIA required context role).

### Applicability
Rendered, non-aria-hidden elements with a `role` attribute whose effective role has required
owned elements in the table (tables-values §2): feed, grid, list, listbox, menu, menubar, row,
rowgroup, suggestion, table, tablist, tree, treegrid. Native elements without a role attribute
(`ul`, `table`, `select`) are N/A. `combobox` and `radiogroup` are N/A (no required children in
axe's data).

### Check `aria-required-children` (any)
1. If `aria-busy="true"`: pass, data `{messageKey:"aria-busy"}`.
2. Collect owned elements. If any owned element has a role not in the allowed set for X, fail:
   `{messageKey:"unallowed", values:"<descriptor>, <descriptor>"}` with `relatedNodes` the
   offending elements. A descriptor is the tag name for an element with an implicit role
   (`button`, `a`, `img`), `[role=<token>]` for an element with an explicit role, or
   `<tag>[<attr>]` for a generic element that became owned because of an attribute
   (`div[tabindex]`, `div[aria-label]`, `div[aria-live]`). Unknown roles (`role=foo`) are
   ignored rather than unallowed.
3. Otherwise, if at least one owned element has an allowed role: pass (data null).
4. Otherwise (no allowed owned element): fail, data = array of the allowed roles
   (tables-values §2 order). Such a failure becomes **incomplete** instead of violation when the
   element has no owned content at all (no child elements and no non-whitespace text, or only
   hidden children) **and** its role is in the option `reviewEmpty`.

`reviewEmpty` default as observed: list, listbox, menu, menubar, tablist, grid, table, tree,
treegrid, rowgroup (the public check-options doc lists doc-bibliography and doc-endnotes in place
of menu and menubar; black box shows menu and menubar reviewed, and feed and row not).

### Outcome
V (critical) on failure; I (critical) for a reviewEmpty case; P otherwise.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=list><div role=listitem>a</div></div>` | P any[aria-required-children] |
| 2 | `<div role=list><div>a</div></div>` | V imp=critical any[aria-required-children=["listitem"]] |
| 3 | `<div role=list></div>` | I any[aria-required-children=["listitem"]] |
| 4 | `<div role=list><div role=listitem>a</div><button>b</button></div>` | V {"messageKey":"unallowed","values":"button"} rel [["button"]] |
| 5 | `<div role=list><div role=listitem>a</div><div tabindex=0>b</div></div>` | V {"messageKey":"unallowed","values":"div[tabindex]"} |
| 6 | `<div role=menu><div role=menuitem>a</div><div role=listitem>b</div></div>` | V values "[role=listitem]" |
| 7 | `<div role=list><div role=listitem>a</div><button>b</button><a href=#>c</a></div>` | V values "button, a", rel [["button"],["a"]] |
| 8 | `<div role=list aria-busy=true></div>` | P {"messageKey":"aria-busy"} |
| 9 | `<div role=list><div role=listitem style=display:none>a</div></div>` | I ["listitem"] |
| 10 | `<div role=list>hello</div>` / `<div role=list>   </div>` | V / I |
| 11 | `<div role=feed></div>` | V ["article"] (feed not reviewed) |
| 12 | `<div role=table><div role=row></div></div>` | V row ["cell","columnheader","gridcell","rowheader"]; P table |
| 13 | `<div role=table><div role=rowgroup><div role=row><div role=cell>a</div></div></div></div>` | P all three |
| 14 | `<div role=tablist aria-owns=t></div><div id=t role=tab>a</div>` | P |
| 15 | `<div role=list><div role=presentation><div role=listitem>a</div></div></div>` | P |
| 16 | `<div role=list id=h></div>`, shadow `<div role=listitem>x</div>` | P |
| 17 | `<div role=listbox aria-label=l><div role=option aria-selected=false>a</div><div role=foo>b</div></div>` | P |
| 18 | `<div role=list><div role=listitem>a</div><span aria-hidden=true>x</span></div>` | P |
| 19 | `<div role=list><div role=listitem>a</div><p>b</p></div>` | P |
| 20 | `<ul><div>a</div></ul>`, `<div role=radiogroup aria-label=x></div>` | N/A |
| 21 | case 3 with options `{"checks":{"aria-required-children":{"options":{"reviewEmpty":[]}}}}` | V |
| 22 | `<div role=combobox aria-expanded=true aria-controls=l><input aria-label=c><div role=listbox id=l><div role=option>o</div></div></div>` | P for the listbox; combobox N/A |
| 23 | `<div role=list aria-owns=b><div role=listitem>a</div></div><button id=b>x</button>` | V unallowed "button", rel [["#b"]] |

### Deviations
- WAI-ARIA 1.2 requires `radio` owned by `radiogroup`; axe does not check radiogroup.
- ACT bc4a75 fails empty containers; axe sends most of them to review.
- ARIA 1.2 lets `list` own `listitem` only; axe agrees. A `<p>` child is transparent although
  HTML-AAM maps `<p>` to role paragraph.

## aria-required-parent

- Tags: `cat.aria, wcag2a, wcag131, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-9.3.1`
- Impact: critical. Enabled. WCAG 1.3.1. ACT `ff89c9`.

### Applicability
Rendered, non-aria-hidden elements with a `role` attribute whose effective role has a required
context: caption, cell, columnheader, gridcell, listitem, menuitem, menuitemcheckbox,
menuitemradio, option, row, rowgroup, rowheader, tab, treeitem. Native `li`, `tr`, `td`, `option`
are N/A (they have no role attribute).

### Check `aria-required-parent` (any)
Walk up from the element (DOM parent, or the element whose `aria-owns` lists it; through shadow
host and slot assignment). Skip ancestors that are generic, have no role, or are
`none`/`presentation`. The first ancestor with a role decides:
- its role is in the required list for the element (tables-values §2): pass;
- its role is `group` and `group` is in the list: continue upward; the next role-bearing
  ancestor must be one of the remaining (non-group) required roles;
- otherwise fail with data = the required roles still acceptable (the full list, or, after a
  group, the list without `group`).
A native element with that implicit role counts (`<ul>` for listitem, `<table>` for a
`role=row` `tr`). The parent's role is read from its **first** role token only: a
`role="foo list"` parent does not satisfy listitem (case 15).

Option `ownGroupRoles` (public check-options doc, default `listitem, treeitem`): roles whose
group may sit inside an element of the same role. Observed: treeitem > group > treeitem passes,
but list > listitem > group > listitem fails for the inner listitem (case 16).

### Outcome
V (critical) on failure; else P.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div role=list><div role=listitem>a</div></div>` | P any[aria-required-parent] |
| 2 | `<ul><div role=listitem>a</div></ul>` | P |
| 3 | `<div role=list><div><div role=listitem>a</div></div></div>` | P (generic skipped) |
| 4 | `<div role=list><div role=region aria-label=r><div role=listitem>a</div></div></div>` | V ["list"] |
| 5 | `<div role=listbox aria-label=l aria-owns=o></div><div id=o role=option>a</div>` | P |
| 6 | `<div role=group><div role=menuitem>a</div></div>` | V ["menu","menubar"] |
| 7 | `<div role=tree aria-label=t><div role=group><div role=treeitem>a</div></div></div>` | P |
| 8 | `<div role=group><div role=option>a</div></div>` | V ["listbox"] |
| 9 | `<div><div role=row><div role=cell>a</div></div></div>` | V row ["grid","rowgroup","table","treegrid"]; P cell |
| 10 | `<div role=rowgroup><div role=row><div role=cell>a</div></div></div>` | V rowgroup ["grid","table","treegrid"]; P row, cell |
| 11 | `<table><tr role=row><td>a</td></tr></table>` | P |
| 12 | `<div><div role=listitem hidden>a</div></div>` | N/A |
| 13 | `<div role=list id=h></div>`, shadow `<div role=listitem>x</div>` | P |
| 14 | `<div id=h><div role=listitem>x</div></div>`, shadow `<div role=list><slot></slot></div>` | P |
| 15 | `<div role="foo list"><div role=listitem>a</div></div>` | V ["list"] |
| 16 | `<div role=list><div role=listitem>a<div role=group><div role=listitem>b</div></div></div></div>` | V inner listitem ["list"]; P outer |
| 17 | `<div role=directory><div role=listitem>a</div></div>` | V ["list"] |
| 18 | `<div role=LIST><div role=LISTITEM>a</div></div>` | P |
| 19 | `<div role=listbox aria-label=x><div aria-hidden=true><div role=option>a</div></div></div>` | N/A |

### Deviations
- WAI-ARIA 1.2 lists `directory` as a valid context for `listitem`; axe rejects it (case 17).
- Parent role resolution ignores fallback tokens (case 15), unlike the role resolution used by
  the other ARIA rules.
- The `ownGroupRoles` behaviour for listitem documented publicly was not reproduced (case 16).

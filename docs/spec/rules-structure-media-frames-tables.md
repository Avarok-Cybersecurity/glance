# Frames and tables: frame-focusable-content, frame-title, frame-title-unique, table-fake-caption, td-has-header, td-headers-attr, th-has-data-cells

Notation: rules-visual-00-conventions.md. Frame cases marked (inj) had axe injected into each
frame (see conventions); the others ran in the top document only with `about:blank` frames.
`T` cells: `h` = `<th>h</th>`, `d` = `<td>d</td>`; rows separated by `/`.

## frame-focusable-content

serious; `cat.keyboard, wcag2a, wcag211, TTv5, TT4.a, EN-301-549, EN-9.2.1.1, RGAAv4,
RGAA-7.3.2`; WCAG 2.1.1; ACT akn7bn. `any: [frame-focusable-content]`, data null.
**Applicability:** evaluated **inside** a frame document whose host `<iframe>` (or any
ancestor frame host) has a negative `tabindex` (`-1`, `-2`). The node is the frame's `<html>`,
target `["iframe","html"]`; a frame nested inside such a frame gets its own node
`["iframe","iframe","html"]`. Frames with tabindex ≥ 0 or none: NA. Without axe running inside
the frame the rule is NA (it cannot see the content). **Check:** fails when the frame document
contains an element in the sequential focus order (link, enabled button…); passes when its
focusable elements all have `tabindex=-1`, are disabled, or there are none (a tall scrollable
frame body does not count, nor does a nested iframe element). **Facts:** frame tree, host
tabindex, focusability inside the frame.

| # | (inj) host iframe | frame content | out |
|---|---|---|---|
| 1 | `tabindex="-1"` | `<a href="#">x</a>` | V |
| 2 | `tabindex="-1"` | `<button>x</button>` | V |
| 3 | `tabindex="-2"` | link | V |
| 4 | `tabindex="-1"` | `<p>x</p>` | P |
| 5 | `tabindex="-1"` | `<button tabindex="-1">`; `<button disabled>` | P |
| 6 | `tabindex="-1" style="height:50px"` | 400px tall div | P |
| 7 | `tabindex="0"`; none | button / link | NA |
| 8 | `tabindex="-1"` | a nested titled iframe with text | P, P (outer and inner) |
| 9 | `tabindex="-1"`, no injection | link | NA |

## frame-title

serious; `cat.text-alternatives, wcag2a, wcag412, section508, section508.22.i, TTv5, TT12.d,
EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-2.1.1`; WCAG 4.1.2; ACT cae760. `any: [non-empty-title,
aria-label, aria-labelledby, presentational-role]`. **Applicability:** rendered `<iframe>` /
`<frame>` elements that are not aria-hidden and not removed from the focus order
(`tabindex="-1"` → NA). `<object>` is not covered. **Checks:** as in the images chapter;
presentational-role passes for `role=none|presentation` with `{"role":…}` data; `name` does
not name a frame.

| # | iframe attributes | out | data |
|---|---|---|---|
| 1 | `title="Map"` | P non-empty-title | |
| 2 | none; `name="map"` only | V | non-empty-title noAttr |
| 3 | `title=""`; `title="  "` | V | emptyAttr |
| 4 | `aria-label="Map"`; `aria-labelledby` to a span | P | |
| 5 | `role="presentation"`; `role="none"` | P | `{"role":"presentation"}` / `{"role":"none"}` |
| 6 | `role="none" tabindex="-1"`; `tabindex="-1"` | NA | |
| 7 | `display:none`; `aria-hidden="true"` | NA | |

## frame-title-unique

serious; `cat.text-alternatives, wcag2a, wcag412, TTv5, TT12.d, EN-301-549, EN-9.4.1.2, RGAAv4,
RGAA-2.2.1`; WCAG 4.1.2; ACT 4b1c6c. `none: [unique-frame-title]`. **Applicability:** rendered
`<iframe>`/`<frame>` with a non-empty `title` attribute (names from `aria-label` do not count;
presentational frames still count). **Check:** data is the normalised title (lowercased,
internal whitespace collapsed, trimmed) as a string, on every node. When another applicable
frame has the same normalised title, every frame in the group is **incomplete** (never
violation); hidden frames do not take part; `src` is not considered.

| # | frames | out | data |
|---|---|---|---|
| 1 | `title="A"`, `title="B"` | P, P | `"a"`, `"b"` |
| 2 | two `title="A"` (same or different src) | I, I | `"a"` |
| 3 | `"Map A"` and `" map  a "` | I, I | `"map a"` |
| 4 | `"A"` and hidden `"A"` | P (one node) | |
| 5 | two `aria-label="A"`; no titles | NA | |
| 6 | single `"A"` | P | |
| 7 | `role="presentation" title="A"` + `title="A"` | I, I | |

## table-fake-caption

serious; `cat.tables, experimental, wcag2a, wcag131, section508, section508.22.g, EN-301-549,
EN-9.1.3.1, RGAAv4, RGAA-5.4.1` (off by default). `all: [caption-faked]`, data null.
**Applicability:** `<table>` elements judged to be **data tables** (layout tables, including
role=presentation and plain all-`td` grids, are NA), with more than one column. **Check:**
fails when the first row consists of a single cell spanning every column (even if a real
`<caption>` also exists); passes otherwise. The data-table heuristic itself is shared with
other table rules (see agent B / A concept files if specified there; observed here: a table
with any `th` or a `caption` is treated as data).

| # | table | out |
|---|---|---|
| 1 | `<tr><th colspan=2>Caption</th></tr>` / d d | V |
| 2 | `<caption>Cap</caption>` / d d | P |
| 3 | `<td colspan=2>Caption</td>` / d d (no th) | NA |
| 4 | single column; plain 2×2 td | NA |
| 5 | `<td colspan=2>x</td><td>y</td>` / 3 tds | NA |
| 6 | role=presentation with colspan row | NA |
| 7 | `th colspan=3` / h h h / d d d | V |
| 8 | caption + `th colspan=2` row / d d | V |

## td-has-header

critical; `cat.tables, experimental, wcag2a, wcag131, section508, section508.22.g, TTv5,
TT14.b, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-5.7.4` (off by default). `all: [td-has-header]`,
data null. **Applicability:** data tables (by the table heuristics; an all-`td` grid qualifies
when large) with at least 4 rows or at least 4 columns: 3×3 NA, 4×3 and 3×4 applicable,
role=presentation NA. **Check:** every **non-empty** `td` must have a header: a `th` in its row
or column (or scoped to it). Fails with `relatedNodes` = every non-empty data cell lacking one,
in document order. A cell that has a `headers` attribute counts as having a header even when
the referenced cell is a `td` (#7); the referenced `td` itself still needs one.

| # | table | out |
|---|---|---|
| 1 | 3×3 d | NA |
| 2 | 4×4 d | V rel all 16 cells |
| 3 | 4 rows × 3 cols d; 3 rows × 4 cols d | V rel 12 cells |
| 4 | first row h h h h, then 3 rows d | P |
| 5 | first column h, 4 rows | P |
| 6 | 4×4 empty `td` | P |
| 7 | 4×4 d with `<td id=h1>` and one `<td headers=h1>` | V rel 15 cells: every cell except the one with `headers` (`#h1` included) |
| 8 | role=presentation 4×4 | NA |

## td-headers-attr

serious; `cat.tables, wcag2a, wcag131, section508, section508.22.g, TTv5, TT14.b, EN-301-549,
EN-9.1.3.1, RGAAv4, RGAA-5.7.4`; WCAG 1.3.1; ACT a25f45. `all: [td-headers-attr]`.
**Applicability:** `<table>` (not presentational), one node per table. **Check:** for every cell
with a `headers` attribute, each listed id must be another cell **of the same table** that is a
header cell (`th`; a `th` cell with `headers` pointing to another `th` is fine; hidden headers
are fine). Fail data, first problem found: `{"messageKey":"cell-header-not-in-table"}` (an id
missing or in another table; a list with one bad id fails), `{"messageKey":"cell-header-not-th"}`
(points to a `td`), `{"messageKey":"header-refs-self"}` (lists its own id). relatedNodes = the
offending cells. `headers=""` → **incomplete**, data null, rel the cell. Tables with no
`headers` attribute pass.

| # | table | out | data |
|---|---|---|---|
| 1 | `<th id=h>` / `<td headers=h>` | P | |
| 2 | `<td headers=nope>` | V | cell-header-not-in-table rel td |
| 3 | `<td id=h>` / `<td headers=h>` | V | cell-header-not-th |
| 4 | `<td id=s headers=s>` | V | header-refs-self rel #s |
| 5 | header in another table | V (2nd table) + P (1st) | not-in-table |
| 6 | `headers=""` | I | |
| 7 | `headers="h x"` with h valid | V | not-in-table |
| 8 | no headers attribute; hidden th target; th→th | P | |
| 9 | role=presentation table | NA | |

## th-has-data-cells

serious; `cat.tables, wcag2a, wcag131, section508, section508.22.g, TTv5, TT14.b, EN-301-549,
EN-9.1.3.1, RGAAv4, RGAA-5.7.1`; WCAG 1.3.1; ACT d0f69e. `all: [th-has-data-cells]`, data null.
**Applicability:** native data tables (presentational tables and ARIA `role=table` grids NA).
**Check:** every non-empty header must describe at least one cell; an empty data cell still
counts as described, and so does another header cell to its right (a `th` acts as a row
header for later cells in its row). Failure is reported as **incomplete** (never violation)
with relatedNodes = the headers that describe nothing.

| # | table | out |
|---|---|---|
| 1 | h / d; h / empty td; `th scope=row` + d | P |
| 2 | h h (no data rows) | I rel second th |
| 3 | h h h (no data rows) | I rel third th only |
| 4 | h h / d empty | P |
| 5 | empty th + h / d d | P |
| 6 | `th id=h scope=row` / `<td headers=h>` | P |
| 7 | `role=table` divs with or without cells; role=presentation table | NA |

**Facts for all table rules:** DOM table structure (rows, cells, colspan/rowspan, scope,
headers, ids), ARIA roles, the data-vs-layout table decision, cell text emptiness, visibility.

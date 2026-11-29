# ARIA data tables: HTML elements

Source basis: HTML-AAM (implicit role mappings), ARIA in HTML (html-aria: allowed roles and
attributes per element). Verified black box with a sweep of 95 element forms x 53 ARIA
attributes under aria-allowed-attr, plus aria-roledescription and aria-prohibited-attr sweeps.
Notation: rules-aria-00-conventions.md.

## 1. Implicit roles as the ARIA rules resolve them (no role attribute)

The "extra attributes" column is what aria-allowed-attr accepted beyond the globals
(rules-aria-tables-roles.md §1); it pins down which role axe used. Elements were placed in a
minimal valid context (li in ul, td in table, option in select, area in map).

| Element form | Role used | Extra attributes observed |
|---|---|---|
| `a[href]`, `area[href]` | link | expanded |
| `a` (no href) | none (generic) | — |
| `article` | article | expanded, posinset, setsize |
| `aside` | complementary | expanded |
| `button`, `input[type=button\|submit\|reset\|image]` | button | expanded, pressed |
| `summary` (in details) | button | expanded, pressed |
| `dd` | definition | expanded |
| `dfn`, `dt` | term | expanded |
| `details`, `fieldset`, `optgroup` | group | activedescendant, expanded |
| `dialog` | dialog | expanded, modal |
| `figure` | figure | expanded |
| `footer`, `header` (body level) | contentinfo, banner | expanded |
| `form` (no accessible name) | none | — |
| `h1`…`h6` | heading | expanded, level |
| `hr` | separator | orientation, valuemax, valuemin, valuenow, valuetext |
| `img[alt=x]`, `img` without alt | img | expanded |
| `img[alt=""]` | presentation | — |
| `input` text, email, password, search, tel, url, and also color, date, file | textbox | activedescendant, autocomplete, multiline, placeholder, readonly, required |
| `input[list]` (with datalist), `select` | combobox | activedescendant, autocomplete, expanded, orientation, readonly, required |
| `select[multiple]` | listbox | activedescendant, expanded, multiselectable, orientation, readonly, required |
| `input[type=checkbox]` | checkbox | checked, expanded, readonly, required |
| `input[type=radio]` | radio | checked, posinset, required, setsize |
| `input[type=number]` | spinbutton | activedescendant, readonly, required, valuemax, valuemin, valuenow, valuetext |
| `input[type=range]` | slider | orientation, readonly, required, valuemax, valuemin, valuenow, valuetext |
| `textarea` | textbox | as textbox |
| `li` | listitem | expanded, level, posinset, setsize |
| `main` | main | expanded |
| `math` | math | expanded |
| `menu`, `ol`, `ul` | list | expanded |
| `meter` | meter | valuemax, valuemin, valuenow, valuetext |
| `nav` | navigation | expanded |
| `option` | option | checked, posinset, selected, setsize |
| `output` | status | expanded |
| `progress` | progressbar | expanded, valuemax, valuemin, valuenow, valuetext |
| `search` | search | expanded |
| `section` with aria-label / without | region / none | expanded / — |
| `table` | table | colcount, expanded, rowcount |
| `tr` | row | activedescendant, colindex, expanded, level, posinset, rowindex, selected, setsize |
| `td` | cell | colindex, colspan, expanded, rowindex, rowspan |
| `th` | columnheader | colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected, sort |
| `tbody`, `thead`, `tfoot` | rowgroup | — |
| `abbr, address, audio, b, bdi, blockquote, canvas, caption, cite, code, data, datalist, del, div, em, embed, figcaption, hgroup, i, iframe, ins, kbd, label, legend, mark, object, p, pre, q, ruby, rt, s, samp, small, span, strong, sub, sup, svg, time, u, var, video` | role without extra attributes (generic, a structural role with none, or no role) | — |

Observed differences from HTML-AAM:
- `input[type=color]`, `input[type=date]` and `input[type=file]` accept the textbox
  attributes; HTML-AAM gives them no ARIA role.
- `summary` resolves to button (HTML-AAM: no corresponding role, exposed as a disclosure
  button by browsers).
- `form` without a name is treated as having no form role (HTML-AAM: form only when named, so
  this matches).
- `p` is not treated as role paragraph by aria-roledescription (it fails as "no role"), whereas
  `role=paragraph` is reviewed.
- `dd` accepts aria-expanded via definition but is still judged as a no-role element by
  aria-prohibited-attr.
- `img` without alt is treated as img (html-aria: img with no alt has role img).
- `input[type=hidden]` and `option` inside a closed `select` were not testable (not rendered or
  not selected); `option` in the sweep above was selected inside a `select`.

## 2. Elements that may carry no ARIA attributes (aria-allowed-attr-elm)

Observed failing `aria-allowed-attr-elm` for every global attribute except `aria-hidden`,
`aria-colindextext` and `aria-rowindextext`:

| Element | aria-hidden accepted? |
|---|---|
| `br` | yes |
| `wbr` | yes |
| `picture` | yes |
| `col` | no (aria-hidden also fails) |
| `colgroup` | no (aria-hidden also fails) |

html-aria says `br`, `wbr`: only `aria-hidden` allowed; `picture`, `col`, `colgroup`: no ARIA
attributes. axe lets `aria-hidden` on `picture` and lets the two `*indextext` attributes through
everywhere. Elements that html-aria also forbids ARIA on (`base`, `head`, `html`, `link`, `meta`,
`noscript`, `script`, `slot`, `style`, `template`, `title`) are never selected because they are
not rendered.

data shape: `{messageKey: "singular"|"plural", nodeName: "<tag>", values: 'aria-label="x"'}`
(values is one string; multiple attributes are joined with ", ").

## 3. Element-level conflicts handled by aria-conditional-attr
- `input[type=checkbox]`, `input[type=radio]`: `aria-checked` must agree with the native
  checked/indeterminate state (rules-aria-attrs-allowed.md).
- `tr` / `role=row` inside table or grid: `aria-posinset`, `aria-setsize`, `aria-expanded`,
  `aria-level` not allowed.

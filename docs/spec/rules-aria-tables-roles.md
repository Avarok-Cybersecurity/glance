# ARIA data tables: roles

Observed tables for axe-core 4.14.1, derived from WAI-ARIA 1.2 (§5.4 role definitions, §6.6
attribute index), the WAI-ARIA 1.3 draft for the newer names, DPUB-ARIA 1.1, and **verified
black box** by sweeps: 130 role values x 53 ARIA attributes on a `div` (6,890 nodes), and 95
HTML element forms x 53 attributes. Where axe differs from the standard, the observed value is
given and the difference noted. Notation: rules-aria-00-conventions.md.

## 1. Supported attributes per role (aria-allowed-attr)

**Global (accepted on every role, on no role, on unknown roles):** aria-atomic,
aria-braillelabel, aria-brailleroledescription, aria-busy, aria-colindextext, aria-controls,
aria-current, aria-describedby, aria-description, aria-details, aria-disabled, aria-dropeffect,
aria-errormessage, aria-flowto, aria-grabbed, aria-haspopup, aria-hidden, aria-invalid,
aria-keyshortcuts, aria-label, aria-labelledby, aria-live, aria-owns, aria-relevant,
aria-roledescription, aria-rowindextext. (`aria-actions` is known to aria-valid-attr but was not
in the sweep.)

Compared with WAI-ARIA 1.2 globals: axe additionally treats aria-disabled, aria-errormessage,
aria-haspopup, aria-invalid (deprecated as globals in 1.2 but still allowed) as global, plus the
1.3 names. aria-colindextext/aria-rowindextext are cell/row attributes in the 1.3 draft but
global in axe.

**Extra attributes per role** (in addition to the globals; `aria-` prefix omitted):

| Role | Extra supported attributes |
|---|---|
| alert | expanded |
| alertdialog | expanded, modal |
| application | activedescendant, expanded |
| article | expanded, posinset, setsize |
| banner | expanded |
| button | expanded, pressed |
| cell | colindex, colspan, expanded, rowindex, rowspan |
| checkbox | checked, expanded, readonly, required |
| columnheader | colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected, sort |
| combobox | activedescendant, autocomplete, expanded, orientation, readonly, required |
| comment | level, posinset, setsize |
| complementary | expanded |
| contentinfo | expanded |
| definition | expanded |
| dialog | expanded, modal |
| directory | expanded |
| document | expanded |
| feed | expanded |
| figure | expanded |
| form | expanded |
| grid | activedescendant, colcount, expanded, level, multiselectable, readonly, rowcount |
| gridcell | colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected |
| group | activedescendant, expanded |
| heading | expanded, level |
| image | expanded |
| img | expanded |
| link | expanded |
| list | expanded |
| listbox | activedescendant, expanded, multiselectable, orientation, readonly, required |
| listitem | expanded, level, posinset, setsize |
| log | expanded |
| main | expanded |
| marquee | expanded |
| math | expanded |
| menu | activedescendant, expanded, orientation |
| menubar | activedescendant, expanded, orientation |
| menuitem | expanded, posinset, setsize |
| menuitemcheckbox | checked, expanded, posinset, readonly, setsize |
| menuitemradio | checked, expanded, posinset, readonly, setsize |
| meter | valuemax, valuemin, valuenow, valuetext |
| navigation | expanded |
| note | expanded |
| option | checked, posinset, selected, setsize |
| progressbar | expanded, valuemax, valuemin, valuenow, valuetext |
| radio | checked, posinset, required, setsize |
| radiogroup | activedescendant, expanded, orientation, readonly, required |
| region | expanded |
| row | activedescendant, colindex, expanded, level, posinset, rowindex, selected, setsize |
| rowheader | colindex, colspan, expanded, readonly, required, rowindex, rowspan, selected, sort |
| scrollbar | orientation, valuemax, valuemin, valuenow, valuetext |
| search | expanded |
| searchbox | activedescendant, autocomplete, multiline, placeholder, readonly, required |
| separator | orientation, valuemax, valuemin, valuenow, valuetext |
| slider | orientation, readonly, required, valuemax, valuemin, valuenow, valuetext |
| spinbutton | activedescendant, readonly, required, valuemax, valuemin, valuenow, valuetext |
| status | expanded |
| switch | checked, expanded, readonly, required |
| tab | expanded, posinset, selected, setsize |
| table | colcount, expanded, rowcount |
| tablist | activedescendant, expanded, level, multiselectable, orientation |
| tabpanel | expanded |
| term | expanded |
| textbox | activedescendant, autocomplete, multiline, placeholder, readonly, required |
| timer | expanded |
| toolbar | activedescendant, expanded, orientation |
| tooltip | expanded |
| tree | activedescendant, expanded, multiselectable, orientation, required |
| treegrid | activedescendant, colcount, expanded, level, multiselectable, orientation, readonly, required, rowcount |
| treeitem | checked, expanded, level, posinset, selected, setsize |

Roles with no extra attributes (globals only): blockquote, caption, code, deletion, emphasis,
generic, insertion, mark, none, paragraph, presentation, rowgroup, strong, subscript,
suggestion, superscript, time, every `doc-*` role, every `graphics-*` role, and any unknown or
abstract role value.

Observed differences from WAI-ARIA 1.2 supported/inherited states:
- `aria-expanded` accepted on many structural roles (alert, alertdialog, article, banner,
  complementary, contentinfo, definition, dialog, directory, document, feed, figure, form,
  group, heading, img/image, list, listitem, log, main, marquee, math, menu, menubar,
  navigation, note, progressbar, region, search, status, table, tabpanel, term, timer, toolbar,
  tooltip).
- `tablist` accepts `aria-level`; `article` accepts `aria-posinset`/`aria-setsize`; `group`
  and `application` accept `aria-activedescendant` (1.2 agrees for these).
- DPUB roles do not inherit their superclass attributes (`doc-backlink` is a link in DPUB-ARIA
  but does not accept `aria-expanded`).
- `option` does not accept `aria-expanded`; `cell` does not accept `aria-readonly`/
  `aria-required`/`aria-selected` (1.2 agrees).

## 2. Required attributes per role (aria-required-attr)

| Role | Required | Notes |
|---|---|---|
| checkbox, menuitemcheckbox, menuitemradio, radio, switch | aria-checked | native checkbox with role switch satisfied natively |
| combobox | aria-expanded, aria-controls | aria-controls only when aria-expanded="true" |
| heading | aria-level | |
| meter | aria-valuenow | |
| scrollbar | aria-valuenow | WAI-ARIA 1.2 also requires aria-controls; axe does not |
| separator | aria-valuenow | only when focusable |
| slider | aria-valuenow | |

No other role (including option, spinbutton, tab, treeitem, gridcell, row, columnheader)
required anything. An empty value counts as missing.

## 3. Role validity (aria-roles, aria-deprecated-role)

**Abstract (aria-roles abstractrole):** command, composite, input, landmark, range, roletype,
section, sectionhead, select, structure, widget, window.

**Rejected as unknown (invalidrole) although defined somewhere:** generic (ARIA 1.2),
doc-pageheader, doc-pagefooter (DPUB-ARIA 1.1). Also unknown: associationlist,
associationlistitemkey, associationlistitemvalue, label, legend, details, summary, frame,
iframe, password, disclosure, irrelevant, and any made-up token.

**Accepted:** every concrete WAI-ARIA 1.2 role except generic; the 1.3 draft roles comment,
mark, suggestion, sectionheader, sectionfooter; `image` (1.3 synonym of img); `text`; the DPUB
roles except the two above; graphics-document, graphics-object, graphics-symbol.

**Deprecated (aria-deprecated-role, minor):** directory (WAI-ARIA 1.2), doc-biblioentry,
doc-endnote (DPUB-ARIA 1.1).

**Roles naming-prohibited (aria-prohibited-attr: aria-label, aria-labelledby):** caption, code,
deletion, emphasis, generic, insertion, mark, none, paragraph, presentation, strong, subscript,
suggestion, superscript; plus HTML elements without a role listed in
rules-aria-attrs-prohibited-required.md, and DPUB roles on `div`. WAI-ARIA 1.2's
naming-prohibited list is caption, code, deletion, emphasis, generic, insertion, paragraph,
presentation, strong, subscript, superscript; axe adds mark and suggestion (1.3 draft) and
`none` (synonym of presentation).

**Roles accepting aria-roledescription without review:** option `supportedRoles` default
button, img, checkbox, radio, combobox, menuitemcheckbox, menuitemradio (public check-options
doc, confirmed; `image` also passes as a synonym of img).

**Roles with presentational children (nested-interactive):** button, checkbox, img, math,
menuitemcheckbox, menuitemradio, meter, option, progressbar, radio, scrollbar, separator,
slider, switch, tab (WAI-ARIA 1.2 "Children Presentational: True"; confirmed black box).

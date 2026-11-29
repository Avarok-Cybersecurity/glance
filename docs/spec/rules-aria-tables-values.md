# ARIA data tables: value types, context, autocomplete tokens

Basis: WAI-ARIA 1.2 §6.6/§6.7 (attribute value types), the 1.3 draft for newer attributes,
HTML Living Standard §4.10.18.7 (autofill). Every row was checked black box (sweep of 230
attribute/value pairs, rules-aria-attrs-valid.md). Notation: rules-aria-00-conventions.md.

## 1. Known ARIA attributes and value types (aria-valid-attr, aria-valid-attr-value)

Type key: **bool** = `true`/`false`; **bool-u** = bool plus `undefined`; **tri** = `true`,
`false`, `mixed`, `undefined`; **tok** = one token from the list; **toks** = whitespace-separated
tokens from the list; **int** = optional `+`/`-` then digits; **num** = decimal number (`.5`,
`-3`, `1.5`; no exponent); **idref** = one id; **idrefs** = one or more ids; **str** = any
string. Tokens are ASCII case-insensitive; values are not trimmed except for toks.

| Attribute | Type | Allowed values / range (observed) | Empty value |
|---|---|---|---|
| aria-activedescendant | idref | must exist; two ids fail | P |
| aria-atomic | bool | | I empty |
| aria-autocomplete | tok | inline, list, both, none | I empty |
| aria-braillelabel, aria-brailleroledescription | str | | P |
| aria-busy | bool | | I empty |
| aria-checked | tri | | I empty |
| aria-colcount, aria-rowcount | int | any integer incl. -1 and 0 | I empty |
| aria-colindex, aria-rowindex | int | >= 1 | I empty |
| aria-colindextext, aria-rowindextext | str | | P |
| aria-colspan | int | >= 1 | I empty |
| aria-rowspan | int | >= 0 | I empty |
| aria-controls | idrefs | at least one must exist (except combobox with aria-expanded=false) | P |
| aria-current | tok | page, step, location, date, time, true, false; other tokens I | P |
| aria-describedby, aria-labelledby | idrefs | none existing → I (`noId`) | P |
| aria-description | str | | P |
| aria-details | idrefs | at least one must exist | P |
| aria-disabled | bool | | I empty |
| aria-dropeffect (deprecated) | toks | copy, move, link, execute, popup, none | I empty |
| aria-errormessage | idref | existence not checked here; see the aria-errormessage check | P |
| aria-expanded | bool-u | | I empty |
| aria-flowto | idrefs | at least one must exist | P |
| aria-grabbed (deprecated) | bool-u | | |
| aria-haspopup | tok | true, false, menu, listbox, tree, grid, dialog | P |
| aria-hidden | bool-u | | I empty |
| aria-invalid | tok | true, false, grammar, spelling | I empty |
| aria-keyshortcuts | str | | P |
| aria-label | str | | P |
| aria-level | int | >= 1 (> 6 sent to review by the aria-level check) | I empty |
| aria-live | tok | off, polite, assertive | I empty |
| aria-modal, aria-multiline, aria-multiselectable, aria-readonly, aria-required | bool | | I empty |
| aria-orientation | tok | horizontal, vertical, undefined | I empty |
| aria-owns | idrefs | at least one must exist | P |
| aria-placeholder | str | | P |
| aria-posinset | int | >= 1 | I empty |
| aria-pressed | tri | | I empty |
| aria-relevant | toks | additions, removals, text, all | I empty |
| aria-roledescription | str | | P |
| aria-selected | bool-u | | I empty |
| aria-setsize | int | any integer incl. -1 and 0 | I empty |
| aria-sort | tok | ascending, descending, none, other | I empty |
| aria-valuemax, aria-valuemin, aria-valuenow | num | | I empty |
| aria-valuetext | str | | P |
| aria-actions | (1.3) | known name; values not swept | |

Differences from WAI-ARIA 1.2: ARIA describes `aria-setsize`, `aria-colcount` and
`aria-rowcount` as a count or `-1` for unknown, so `0` is not a meaningful value; axe accepts
it. ARIA's
`aria-colspan` >= 1 matches; `aria-rowspan` >= 0 matches. `aria-level` > 6 is valid in ARIA.

## 2. Required context and owned elements

### Required owned elements (aria-required-children; data lists them in this order)
| Role | Allowed owned roles |
|---|---|
| feed | article |
| grid, table, treegrid | rowgroup, row |
| list | listitem |
| listbox | group, option |
| menu, menubar | group, menuitemradio, menuitem, menuitemcheckbox, menu, separator |
| row | cell, columnheader, gridcell, rowheader |
| rowgroup | row |
| suggestion | insertion, deletion |
| tablist | tab |
| tree | group, treeitem |

Differences from WAI-ARIA 1.2: 1.2 lists `radiogroup` → radio (axe: none); menu/menubar do
not list `menu` or `separator` as required owned elements in 1.2 but axe allows them;
`grid`/`treegrid` also own rows via rowgroup in both.

### Required context (aria-required-parent; data lists them in this order)
| Role | Required parent roles |
|---|---|
| caption | figure, table, grid, treegrid |
| cell, columnheader, gridcell, rowheader | row |
| listitem | list |
| menuitem, menuitemcheckbox, menuitemradio | menu, menubar, group |
| option | group, listbox |
| row | grid, rowgroup, table, treegrid |
| rowgroup | grid, table, treegrid |
| tab | tablist |
| treeitem | group, tree |

`group` in a list means "a group that itself sits in one of the other listed roles". After a
group the remaining roles are reported (menuitem: `["menu","menubar"]`, option: `["listbox"]`).
Differences from WAI-ARIA 1.2: listitem also accepts `directory` in 1.2; treeitem's context in
1.2 is group or tree (matches).

## 3. Autocomplete tokens (autocomplete-valid)

**List A, field names (any position 3):** name, honorific-prefix, given-name, additional-name,
family-name, honorific-suffix, nickname, username, new-password, current-password,
one-time-code, organization-title, organization, street-address, address-line1, address-line2,
address-line3, address-level4, address-level3, address-level2, address-level1, country,
country-name, postal-code, cc-name, cc-given-name, cc-additional-name, cc-family-name,
cc-number, cc-exp, cc-exp-month, cc-exp-year, cc-csc, cc-type, transaction-currency,
transaction-amount, language, bday, bday-day, bday-month, bday-year, sex, url, photo, plus all
of list B. Every one of these passed alone.

**List B, contact field names (may follow a contact token):** tel, tel-country-code,
tel-national, tel-area-code, tel-local, tel-local-prefix, tel-local-suffix, tel-extension,
email, impp.

**Contact tokens:** home, work, mobile, fax, pager. **Address-type tokens:** shipping, billing.
**Section token:** `section-` followed by at least one character. **Trailing token:** webauthn.

**State terms (alone only):** on, off, and option `stateTerms` default none, false, true,
disabled, enabled, undefined, null.

**Review values (`ignoredValues` default):** text, pronouns, gender, message, content → I.

Observed invalid examples: birthday, location, xyz, nope, password, date, number, phone,
address, zip, city, state, search, firstname, first-name, fullname, company, title, age, otp,
mail, e-mail, telephone, fname, region, street, chrome-off, nothanks, new-email, cc-exp-date,
middle-name, job-title.

Differences from HTML: HTML's field list matches list A/B (no differences found); HTML permits
`webauthn` only after certain fields and requires the field to suit the control type; axe checks
neither. HTML has no `stateTerms`; only `on`/`off`.

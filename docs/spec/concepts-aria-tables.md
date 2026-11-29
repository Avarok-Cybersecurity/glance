# Concept: the ARIA role and attribute tables the engine enforces

The engine validates ARIA against WAI-ARIA 1.2 (with DPUB-ARIA 1.1, Graphics ARIA 1.0 and a few
ARIA 1.3-draft additions) and validates role use on HTML elements against ARIA in HTML
(html-aria). The tables below are written from those specifications; where black-box behaviour
(rule outcomes, `axe.utils.getStandards()` flags) differs, the row says **DEV**. Authors can patch
all of this with `configure({ standards })` (`api-configure.md`).

## Attribute value types

| Type | Valid value |
|---|---|
| `boolean` | `true` or `false` |
| `nmtoken` | exactly one token from the attribute's list |
| `mntokens` | one or more space-separated tokens from the list |
| `idref` | one id; whether it must resolve is up to each rule |
| `idrefs` | space-separated ids |
| `string` | any string |
| `decimal` | a number (integer or decimal, optional sign) |
| `int` | an integer, not below the attribute's minimum |

The standards data has a per-attribute `caseInsensitive` flag, but no built-in attribute sets it
(**obs**). Empty values (`allowEmpty`, **obs**): allowed for every `string` and `idref(s)`
attribute and for `aria-current` and `aria-haspopup`; not for booleans, other tokens or numbers.

## Attributes (WAI-ARIA 1.2 §6.6/6.7 unless noted)

| Attribute | Type | Values / minimum | Global |
|---|---|---|---|
| `aria-activedescendant` | idref | | |
| `aria-atomic` | boolean | | yes |
| `aria-autocomplete` | nmtoken | `inline list both none` | |
| `aria-busy` | boolean | | yes |
| `aria-checked` | nmtoken | `true false mixed undefined` | |
| `aria-colcount` | int | min −1 | |
| `aria-colindex`, `aria-colspan` | int | min 1 | |
| `aria-controls` | idrefs | | yes |
| `aria-current` | nmtoken | `page step location date time true false` | yes |
| `aria-describedby`, `aria-details`, `aria-flowto`, `aria-labelledby`, `aria-owns` | idrefs | | yes |
| `aria-disabled` | boolean | | yes (1.2 deprecates its global use; the engine keeps it global) |
| `aria-dropeffect` | mntokens | `copy execute link move none popup` | yes, deprecated |
| `aria-errormessage` | idrefs | | yes (**DEV**: 1.2 has `idref`, not global; the engine treats it as `idrefs`, global) |
| `aria-expanded` | nmtoken | `true false undefined` | |
| `aria-grabbed` | nmtoken | `true false undefined` | yes, deprecated |
| `aria-haspopup` | nmtoken | `false true menu listbox tree grid dialog` | yes (1.2 deprecates its global use; the engine keeps it global) |
| `aria-hidden` | nmtoken | `true false undefined` | yes |
| `aria-invalid` | nmtoken | `grammar false spelling true` | yes (1.2 deprecates its global use; the engine keeps it global) |
| `aria-keyshortcuts`, `aria-label`, `aria-roledescription` | string | | yes |
| `aria-level` | int | min 1 | |
| `aria-live` | nmtoken | `assertive off polite` | yes |
| `aria-modal`, `aria-multiline`, `aria-multiselectable`, `aria-readonly`, `aria-required` | boolean | | |
| `aria-orientation` | nmtoken | `horizontal vertical undefined` | |
| `aria-placeholder`, `aria-valuetext` | string | | |
| `aria-posinset`, `aria-rowindex` | int | min 1 | |
| `aria-pressed` | nmtoken | `true false mixed undefined` | |
| `aria-relevant` | mntokens | `additions all removals text` | yes |
| `aria-rowcount`, `aria-setsize` | int | min −1 | |
| `aria-rowspan` | int | min 0 | |
| `aria-selected` | nmtoken | `true false undefined` | |
| `aria-sort` | nmtoken | `ascending descending none other` | |
| `aria-valuemax`, `aria-valuemin`, `aria-valuenow` | decimal | | |
| `aria-description` | string | (ARIA 1.3 draft) | yes |
| `aria-braillelabel`, `aria-brailleroledescription` | string | (ARIA 1.3 draft) | yes |
| `aria-actions` | idrefs | (ARIA 1.3 draft) | yes |

The standards table has 52 attributes in 4.14.1 (**obs**); any other `aria-*` name is invalid.

## Roles: context, owned elements, required states

Required context = an ancestor (through `aria-owns` too) with one of these roles; required owned =
at least one descendant of these roles; required states = attributes that must be present (native
elements may satisfy them implicitly, e.g. `<input type=checkbox>` supplies `aria-checked`, `<h1>`
supplies `aria-level`).

| Role | Required context | Required owned | Required attributes |
|---|---|---|---|
| `caption` | `figure`, `grid`, `table`, `treegrid` | | |
| `cell`, `columnheader`, `rowheader`, `gridcell` | `row` | | |
| `checkbox`, `radio`, `switch` | | | `aria-checked` |
| `combobox` | | | `aria-expanded`, `aria-controls` |
| `feed` | | `article` | |
| `grid`, `treegrid`, `table` | | `row` or `rowgroup` | |
| `heading` | | | `aria-level` |
| `list` | | `listitem` | |
| `listbox` | | `option` or `group` | |
| `listitem` | `list` | | |
| `menu`, `menubar` | | `menuitem`, `menuitemcheckbox`, `menuitemradio`, `group` (**DEV**: also `menu`, `separator`) | |
| `menuitem` | `menu`, `menubar`, `group` | | |
| `menuitemcheckbox`, `menuitemradio` | `menu`, `menubar`, `group` | | `aria-checked` |
| `meter`, `slider` | | | `aria-valuenow` |
| `option` | `listbox`, `group` | | |
| `row` | `grid`, `rowgroup`, `table`, `treegrid` | `cell`, `columnheader`, `gridcell`, `rowheader` | |
| `rowgroup` | `grid`, `table`, `treegrid` | `row` | |
| `scrollbar` | | | `aria-controls`, `aria-valuenow` (**DEV**: only `aria-valuenow`) |
| `separator` (focusable) | | | `aria-valuenow` |
| `tab` | `tablist` | | |
| `tablist` | | `tab` | |
| `tree` | | `treeitem` or `group` | |
| `treeitem` | `tree`, `group` | | |
| `suggestion` (1.3 draft) | | `insertion`, `deletion` | |

`radiogroup` has no required owned role in the engine (**obs**), as in WAI-ARIA 1.2.

Deprecated roles (flagged by `aria-deprecated-role`): `directory`, `doc-biblioentry`,
`doc-endnote` (**obs** flags). Deprecated attributes: `aria-dropeffect`, `aria-grabbed`.

## Name from content

WAI-ARIA 1.2 roles that take their name from content: `button`, `cell`, `checkbox`,
`columnheader`, `gridcell`, `heading`, `link`, `menuitem`, `menuitemcheckbox`, `menuitemradio`,
`option`, `radio`, `row`, `rowheader`, `sectionhead`, `switch`, `tab`, `tooltip`, `treeitem`.
**DEV**: the engine also treats `directory`, `section` (abstract), `figure`, `listitem`, `rowgroup`, `table`, `term`,
`text`, `graphics-object` and the DPUB link roles (`doc-backlink`, `doc-biblioref`,
`doc-glossref`, `doc-noteref`) as named from content (**obs** flags).

## Roles with presentational children

Children of these roles are presentational (WAI-ARIA 1.2 "Children Presentational: True"):
`button`, `checkbox`, `img`, `math`, `menuitemcheckbox`, `menuitemradio`, `meter`, `option`,
`progressbar`, `radio`, `scrollbar`, `separator`, `slider`, `switch`, `tab`, plus `image`,
`doc-pagebreak` and `graphics-symbol` (**obs**). Used by `nested-interactive` and `aria-text`.

## Roles allowed on HTML elements (html-aria)

`aria-allowed-role` (best practice) uses html-aria's "ARIA role, state and property allowances":
elements with no restrictions accept any role; elements such as `a[href]`, `button`, `img` with
non-empty `alt`, `input` types, `li`, `ul`/`ol` accept only the roles html-aria lists; elements like
`area[href]`, `base`, `body`, `datalist`, `head`, `html`, `meta`, `script`, `select[multiple]`,
`style`, `template`, `textarea`, `title` accept no role. html-aria also forbids naming
(`aria-label`/`aria-labelledby`) on elements with prohibited naming (generic containers, `code`,
`p`, …), which `aria-prohibited-attr` enforces. The rule chapters (B) give the per-rule specifics.

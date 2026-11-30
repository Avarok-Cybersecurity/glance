# Concept: roles (implicit mapping, the `role` attribute, presentational conflicts)

Basis: WAI-ARIA 1.2 (§5 roles, §7.4 presentational roles conflict resolution), ARIA in HTML
(html-aria, W3C Recommendation), HTML-AAM, DPUB-ARIA 1.1, Graphics ARIA 1.0. Observed behaviour
from probes `roles.mjs`, `roles2.mjs`, `dpub.mjs`, `focus.mjs` (**obs**). The tables of valid
roles and attributes are in `concepts-aria-tables.md`.

## Effective role of an element

1. If the element has a usable explicit role (below), that role, subject to presentational
   conflict resolution.
2. Otherwise its implicit (native) role from the table below; `null` when HTML gives none.
3. A custom element exposing ElementInternals `role` (`api-frames.md` § externalAPIs) uses that
   as its implicit role. Rules that select elements by a `role` attribute (`aria-required-attr`,
   the element side of `aria-required-parent`/`-children`) do not judge an element whose role
   is only internal; it still counts as another element's parent or owned child (**obs**,
   `integration-fixtures.md` §6).

### The `role` attribute

- The value is trimmed and compared case-insensitively (`" button "`, `BUTTON`, `Button` →
  `button`; **obs**).
- WAI-ARIA allows a space-separated fallback list; the first token that is a valid, non-abstract
  role wins. Rules behave this way (**obs**: `role="foo button"` passes `aria-roles`). (Internally
  the engine also has a strict mode in which any multi-token value yields no explicit role; it is
  not observable through rule results except via that function, so implement the spec.)
- Abstract roles (`command`, `composite`, `input`, `landmark`, `range`, `roletype`, `section`,
  `sectionhead`, `select`, `structure`, `widget`, `window`) and unknown tokens are not usable.
- `generic` is **not** accepted as an author role (**obs**, `isValidRole('generic')` false;
  `role="generic"` yields no explicit role). **DEV** from WAI-ARIA 1.2, where `generic` exists
  but authors are told not to use it.
- Some ARIA 1.3-draft roles are accepted: `comment`, `suggestion`, `mark`, `image` (synonym of
  `img`), `sectionheader`, `sectionfooter`; also 1.2 roles `code`, `time`, `paragraph`,
  `deletion`, `insertion`, `subscript`, `superscript`, `strong`, `emphasis`, `blockquote`,
  `caption`, `term`, `definition`.
- DPUB (`doc-*`) and Graphics (`graphics-document`, `graphics-object`, `graphics-symbol`) roles
  are valid; rules treat DPUB landmark roles as landmarks (**obs** `section role=doc-chapter`
  counted by `landmark-unique`).

### Presentational roles conflict resolution (WAI-ARIA 1.2 §7.4, obs)

`role="none"` / `role="presentation"` is **ignored** (the implicit role applies instead) when the
element is focusable or carries any **global** ARIA attribute (e.g. `aria-label`,
`aria-describedby`, `aria-busy`):

| Element | Effective role |
|---|---|
| `<h1 role="presentation">` | `presentation` |
| `<button role="none">` (focusable) | `button` |
| `<a href role="none">` | `link` |
| `<div role="presentation" tabindex="0">` | `null` (div has no implicit role) |
| `<div role="none" aria-label="x">` / `aria-describedby` / `aria-busy` | `null` |
| `<img role="none" alt="x">` | `none` (`alt` is not an ARIA attribute) |
| `<img role="none" aria-label="x">` | `img` |

**Inherited presentation**: the required owned elements of a presentational element inherit it:
`<table role="presentation"><tr><td>` → `td` is `presentation`; `<ul role="none"><li>` → `li` is
`none`. Content inside them (`<li role=presentation><span>`) is unaffected.

## Implicit roles (obs, html-aria)

| Element (condition) | Role |
|---|---|
| `a[href]`, `area[href]` | `link` |
| `a`, `area` without `href` | none |
| `article` | `article` |
| `aside` | `complementary` |
| `body` | `document` |
| `button`, `summary` (every `summary` in a `details`, **obs**) | `button` |
| `datalist` | `listbox` |
| `details`, `fieldset`, `optgroup` | `group` |
| `dfn`, `dt` | `term` |
| `dd` | `definition` |
| `dialog` | `dialog` |
| `figure` | `figure` |
| `form` with an accessible name | `form`; without a name: none |
| `section` named by `aria-label` or `aria-labelledby` | `region`; without, or named only by `title`: none (**obs**) |
| `header` / `footer` not inside `article`, `aside`, `main`, `nav`, `section` or an element with one of those roles | `banner` / `contentinfo`; inside one: none (**obs** for each container) |
| `h1`–`h6` | `heading` |
| `hr` | `separator` |
| `img` with `alt=""` (with or without `title`) | `presentation` |
| `img` otherwise (including no `alt`) | `img` |
| `input` without `type`, or `type` = `text`, `email`, `tel`, `url`, `password`, `color`, `date`, `file`, `hidden`, or an unknown type | `textbox` (**DEV** from html-aria for `password`, `color`, `date`, `file`, `hidden`, which have no role there) |
| `input` `text`/`email`/`tel`/`url`/`search` with a `list` attribute | `combobox` |
| `input type=search` (no `list`) | `searchbox` |
| `input type=button`, `image`, `reset`, `submit` | `button` |
| `input type=checkbox` / `radio` / `range` / `number` | `checkbox` / `radio` / `slider` / `spinbutton` |
| `li` | `listitem` (also outside a list) |
| `main` | `main` |
| `math` | `math` |
| `menu`, `ol`, `ul` | `list` |
| `meter` | `meter` |
| `nav` | `navigation` |
| `option` | `option` |
| `output` | `status` |
| `progress` | `progressbar` |
| `search` | `search` |
| `select` (no `multiple`, size ≤ 1) | `combobox` |
| `select[multiple]` or `size` > 1 | `listbox` |
| `table` | `table` |
| `td` | `cell`; `gridcell` inside a `table role=grid` (**obs**) or `treegrid` |
| `th` | `rowheader` when it heads a row (a `th` first in a body row followed by data cells, without `scope=col`); otherwise `columnheader` (**obs**: `th` in `thead`, `scope=col`, and a `th` after a `td` → `columnheader`) |
| `textarea` | `textbox` |
| `tr`; `tbody`/`thead`/`tfoot` | `row`; `rowgroup` (**obs** `tbody`) |

No implicit role (obs): `html`, `head`, `address`, `b`, `blockquote`, `code`, `del`, `ins`,
`div`, `dl`, `em`, `hgroup`, `p`, `pre`, `small`, `span`, `strong`, `sub`, `sup`, `svg`, `time`,
`mark`, `iframe`, `video`, `audio`, `canvas`, `label`, `legend`, `object`, `embed`, `picture`,
`abbr`, `cite`, `q`, `s`, `u`, `i`, `kbd`, `samp`, `var`, `wbr`, `ruby`, `data`, `map`,
`template`, `noscript`, `script`, `style`, `title`, `meta`, `link`, `base`. **DEV**: html-aria
maps several of these (`address`→group, `b`/`i`/`span`/`div`…→generic, `blockquote`→blockquote,
`code`→code, `del`/`ins`, `em`/`strong`, `p`→paragraph, `sub`/`sup`, `time`, `mark`,
`hgroup`→group, `html`→document); the engine reports `null` for them.

## Role categories

`commons.aria.getRoleType(role)` returns one of `widget`, `composite`, `structure`, `landmark`,
`window`, `abstract` (WAI-ARIA 1.2 §5.3 categories, with `dialog`/`alertdialog` as `window`).
DPUB and Graphics roles report the category of their WAI-ARIA superclass or `landmark`, e.g.
`doc-chapter` → landmark, `doc-noteref` → `link`, `graphics-document` → structure
(`concepts-aria-tables.md`).

# ARIA, name and form rules: conventions (spec B)

This file explains the notation used in every `rules-aria-*.md` and `rules-names-forms-*.md`
chapter. Shared concepts (result shape, `runOnly`, frames, impact aggregation, selectors in
`target`) belong to the API and concepts chapters written by spec A; they are only referenced here.

## Recording method

All cases were recorded on 2026-11-29 with axe-core 4.14.1 in Chrome Headless Shell
(Playwright 1.65.1), viewport 1280x900, network blocked, using
`tools/blackbox/record.mjs` and a batch variant with identical stripping. Unless a case shows a
full document, the input is a body fragment placed in:

```
<!doctype html><html lang="en"><head><title>t</title></head><body> FRAGMENT </body></html>
```

Rules were run with `runOnly: {type: "rule", values: [ruleId]}`. Running a rule by id this way
also runs rules that are disabled by default (observed for `aria-roledescription`).

A `setup:` note means a script ran after the page loaded and before `axe.run`, usually to attach
an open shadow root (`attachShadow({mode:"open"})`) or to set a DOM property.

## Outcome notation

| Code | Meaning |
|---|---|
| V | node is in `violations` |
| P | node is in `passes` |
| I | node is in `incomplete` |
| N/A | rule is in `inapplicable` (no node selected) |

A node line reads `V target imp=critical any[...] all[...] none[...]`.

- `target` is the node's `target` array; a shadow-DOM node shows a nested array
  (`[["#host","span"]]`).
- Inside a group, `checkId=DATA` gives the check's `data` as JSON; a bare `checkId` had
  `data: null`. `rel=[...]` lists `relatedNodes` targets.
- Reported check lists follow axe's reporting convention (owned by spec A): in a violation,
  `any` lists every any-check (all of them failed) while `all` and `none` list only the checks that
  failed; in a pass, `any` lists only the any-checks that passed and `all`/`none` list every check;
  in incomplete, the lists show the checks that could not decide.
- `imp` is the node impact; it is `-` (null) for passes.

## Common applicability behaviour

Unless a rule chapter says otherwise, every rule in this set:

1. selects only elements that are rendered and not excluded from the accessibility tree:
   `hidden` attribute, `display:none`, `visibility:hidden` and descendants of an element with
   `aria-hidden="true"` are skipped (observed per rule below);
2. descends into open shadow roots; targets inside a shadow tree are reported as nested arrays;
3. resolves `id` references inside the same tree (document or shadow root) as the referring
   element.

Frames were not exercised black box (the recorder injects axe into the top document only); frame
handling is defined in spec A's concepts chapter.

## Rule index (31 rules)

| Rule | Chapter |
|---|---|
| aria-allowed-attr, aria-conditional-attr | rules-aria-attrs-allowed.md |
| aria-prohibited-attr, aria-required-attr | rules-aria-attrs-prohibited-required.md |
| aria-valid-attr, aria-valid-attr-value | rules-aria-attrs-valid.md |
| aria-roles, aria-deprecated-role, aria-roledescription, aria-braille-equivalent | rules-aria-roles.md |
| aria-hidden-body, aria-hidden-focus | rules-aria-hidden.md |
| aria-required-children, aria-required-parent | rules-aria-context.md |
| aria-command-name, aria-input-field-name, aria-toggle-field-name, aria-meter-name, aria-progressbar-name, aria-tooltip-name, aria-tab-name | rules-aria-names.md |
| button-name, input-button-name, link-name, summary-name | rules-names-forms-buttons-links.md |
| label, select-name, form-field-multiple-labels | rules-names-forms-fields.md |
| autocomplete-valid, label-content-name-mismatch, nested-interactive | rules-names-forms-misc.md |

Data tables: `rules-aria-tables-roles.md` (per-role attributes, required attributes, role
validity), `rules-aria-tables-elements.md` (implicit roles of HTML elements as axe resolves them,
element-level restrictions), `rules-aria-tables-values.md` (value types, context and owned
elements, autocomplete tokens). Sources: `SOURCES-B.md`.

## WCAG success criteria referenced by tags

| Tag | Success criterion |
|---|---|
| wcag111 | 1.1.1 Non-text Content (A) |
| wcag131 | 1.3.1 Info and Relationships (A) |
| wcag135 | 1.3.5 Identify Input Purpose (AA, WCAG 2.1) |
| wcag244 | 2.4.4 Link Purpose (In Context) (A) |
| wcag253 | 2.5.3 Label in Name (A, WCAG 2.1) |
| wcag332 | 3.3.2 Labels or Instructions (A) |
| wcag412 | 4.1.2 Name, Role, Value (A) |

## Role resolution used by the ARIA rules (observed)

- The `role` attribute is split on ASCII whitespace; matching of role tokens is ASCII
  case-insensitive for role *lookup* (`role="LINK"` is treated as `link` by aria-allowed-attr),
  but several rules select elements with a case-sensitive attribute match (noted per rule).
- The effective role is the first token that is a known, non-abstract role; if none is, the
  element's implicit role is used. Exceptions observed: aria-required-parent does not accept a
  parent whose first token is unknown (`role="foo list"`), see rules-aria-context.md.
- `generic`, `doc-pageheader` and `doc-pagefooter` are not accepted as author roles (they are
  reported invalid by aria-roles), and DPUB `doc-*` roles on a plain `div` are treated as if no
  role were present by aria-prohibited-attr and aria-roledescription (see tables-roles).
- Presentational conflict resolution: `role="none"`/`"presentation"` is ignored when the element
  is focusable or carries a global ARIA attribute; the element then keeps its implicit role.

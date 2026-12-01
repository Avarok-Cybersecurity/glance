# Concepts: focusability, tab order, language tags

## Focusable (`commons.dom.isFocusable`, probe `focus.mjs`, **obs**)

Basis: HTML "focusable area" and "sequential focus navigation", HTML `disabled`/`inert`.

An element is focusable when it is not hidden for everyone (`concepts-visibility.md`), not inside
an `inert` subtree, not disabled, and either natively focusable or given a valid `tabindex`.

Natively focusable:

- `a[href]`, `area[href]` (in a `map` whether or not an image uses it), `svg a` with
  `href`/`xlink:href`;
- `button`, `select`, `textarea`, `input` of every type except `hidden`;
- `summary`, wherever it is: a lone `summary`, a second `summary` of an open `details` and one
  nested in another `summary` are focusable; one in the closed part of a `details` is hidden
  instead (black-box: conformance/cases/aria-hidden-focus/45-summary-area.html, where the
  reference also reports these through nested-interactive and frame-focusable-content).
  Open: an `area` outside any `map` is reported by the reference although it renders no box;
  glance treats it as hidden.

Any element with a `tabindex` attribute whose value parses as an integer (after trimming
whitespace: `" 0 "` is valid) is focusable, including negative values (`-1`) and positive values
(`5`), and including `svg` elements. A non-numeric `tabindex` (`"abc"`, `""`) gives no
focusability.

Not focusable (**obs**):

- form controls with the `disabled` attribute, and controls inside a `disabled` `fieldset`
  except those inside that fieldset's **first** `legend`;
- `input type=hidden`;
- `iframe` (**DEV**: browsers make iframes focusable), `audio`/`video` with `controls`
  (**DEV**), `contenteditable` elements without `tabindex` (**DEV**: editing hosts are focusable
  in HTML);
- hidden for everyone (`display:none`, `visibility:hidden`, …) or `inert`.

Not affected: `aria-disabled="true"` (still focusable); off-screen positioning or `opacity:0`
(still focusable — these are visual only).

## Tab order (`commons.dom.isInTabOrder`, **obs**)

Focusable and `tabindex` is not negative. `tabindex="-1"` elements are focusable but not in the tab
order. Positive tabindex is in the tab order (the `tabindex` rule reports it separately).

## Interactive / "natively focusable" element test

Rules such as `nested-interactive` and `aria-hidden-focus` combine focusability with the role
category (`concepts-roles.md`); a widget role on a non-focusable element does not make it
focusable.

## Language tags (`html-has-lang`, `html-lang-valid`, `valid-lang`, `html-xml-lang-mismatch`)

Basis: BCP 47 (RFC 5646) and the IANA Language Subtag Registry. The engine checks only the
**primary language subtag** (probe `lang.mjs`, `focus.mjs`, **obs**):

1. Trim the value; an empty or whitespace-only value is "no language".
2. Take the text before the first `-` and lower-case it.
3. It is valid when it appears in the engine's list of primary language subtags, which matches
   the IANA registry's `language` subtags (2- and 3-letter codes, including deprecated ones and
   the special codes `mis`, `mul`, `und`, `zxx`). Of the private-use range `qaa`..`qtz` only
   `qaa` was accepted (`qab` and `qtz` were rejected).

Consequences:

| Value | Valid? | Why |
|---|---|---|
| `en`, `EN`, `"  en  "`, `en-US`, `zh-Hant`, `fil`, `cmn`, `yue`, `jbo`, `tlh`, `aaa` | yes | registered primary subtag |
| `iw`, `ji`, `mo`, `sh` | yes | deprecated but still registered |
| `zxx`, `und`, `mis`, `qaa` | yes | special-purpose / private-use start |
| `en-`, `en--US` | yes | only the part before the first `-` is checked |
| `-en` | yes (**obs**, unexplained: the empty primary part is accepted) |
| `en_US`, `eng`, `xx`, `abcd`, `qab`, `qtz`, `x-pig`, `i-klingon` | no | not a registered primary subtag (ISO 639-2/B `eng` is not in the registry; `x-`/`i-` prefixes are not primary subtags) |

Exact list contents could not be extracted black-box beyond probing; an implementation should
build the list from the IANA registry (`Type: language`, including deprecated entries) and add
`qaa`. Record the registry file date used.

Rule-level behaviour (**obs**):

- `<html lang="">`: `html-has-lang` fails; `html-lang-valid` is inapplicable (it applies only to
  a non-empty value).
- `<p lang="">`: passes `valid-lang` (an empty `lang` on an element declares "unknown language",
  which is allowed); `<p lang=" ">` fails it.
- `xml:lang` is compared with `lang` by primary subtag for `html-xml-lang-mismatch`.

`axe.utils.isValidLang(value)` exposes the subtag test (`api-utils.md`).

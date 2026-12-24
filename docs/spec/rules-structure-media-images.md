# Image rules: area-alt, image-alt, input-image-alt, object-alt, role-img-alt, svg-img-alt, server-side-image-map

Notation: rules-visual-00-conventions.md. Inputs are `<body>` content in a wrapper with
`lang="en"` and a `<title>`. Accessible-name computation and the meaning of `aria-label` /
`aria-labelledby` checks are specified by author B; this file records only how these rules
combine them. Targets are the element named in the input unless noted.

## Shared checks (behaviour as seen in these rules)

| check | passes when | data |
|---|---|---|
| `aria-label` | non-empty trimmed `aria-label` | null |
| `aria-labelledby` | `aria-labelledby` references at least one existing element with text | null |
| `non-empty-title` | non-empty trimmed `title` | fail: `{"messageKey":"noAttr"}` (also when present but empty, as seen on role-img) |
| `non-empty-alt` | non-empty trimmed `alt` | fail: `{"messageKey":"noAttr"}` absent, `{"messageKey":"emptyAttr"}` empty or whitespace |
| `has-alt` | `alt` attribute present (empty allowed) | null |
| `presentational-role` | computed role is `none`/`presentation` (incl. implicit from `alt=""`) | pass `{"role":"presentation"}` or `{"role":"none"}`; fail with conflict: `{"messageKey":"focusable","role":"img"}` (focusable) or `{"messageKey":"globalAria","role":"img"}` (global ARIA attribute such as `aria-describedby`, `aria-live`) |
| `alt-space-value` (none) | fires when `alt` consists only of whitespace (space, `&nbsp;`), unless the image is presentational as `presentational-role` sees it: `role=none`/`presentation` alone, not overridden by focus or global ARIA, not in a fallback list (`role="none img"` still fires). Black-box: conformance/cases/image-alt/70-space-alt-presentational.html | null |
| `explicit-label` / `implicit-label` | a `<label for>` / wrapping `<label>` gives a name | `{"explicitLabel":"Go"}` / `{"implicitLabel":"Go Submit"}` (the wrapping label's text plus the control's own default name), relatedNodes = label |
| `svg-non-empty-title` | first-level `<title>` child of the svg has text | fail `{"messageKey":"noTitle"}` (no direct title child; a title inside `<g>` does not count) or `{"messageKey":"emptyTitle"}` (empty/whitespace) |
| `exists` (none) | fires for every applicable node | null |

## area-alt

critical; `cat.text-alternatives, wcag2a, wcag244, wcag412, section508, section508.22.a, TTv5,
TT6.a, EN-301-549, EN-9.2.4.4, EN-9.4.1.2, ACT, RGAAv4, RGAA-1.1.2`; WCAG 2.4.4, 4.1.2; ACT
c487ae. `any: [non-empty-alt, aria-label, aria-labelledby, non-empty-title]`.
**Applicability:** `<area href>` inside a `<map>`, whether or not an image uses the map;
`aria-hidden` does not exclude it. `<area>` without href: NA. **Facts:** DOM, ARIA names.

| # | `<map name=m><area href=# shape=rect coords=0,0,10,10 …>` (with a 50×50 `<img usemap=#m alt=map>`) | out |
|---|---|---|
| 1 | `alt="Go"` | P non-empty-alt |
| 2 | no alt | V non-empty-alt noAttr, aria-label, aria-labelledby, non-empty-title noAttr |
| 3 | `alt=""`, `alt="  "` | V non-empty-alt emptyAttr |
| 4 | `aria-label="Go"`; `aria-labelledby` to a span | P via that check |
| 5 | `title="Go"` | P non-empty-title |
| 6 | no href | NA |
| 7 | map not referenced by any image, no alt | V |
| 8 | `aria-hidden="true"`, no alt | V |

## image-alt

critical; `cat.text-alternatives, wcag2a, wcag111, section508, section508.22.a, TTv5, TT7.a,
TT7.b, EN-301-549, EN-9.1.1.1, ACT, RGAAv4, RGAA-1.1.1`; WCAG 1.1.1; ACT 23a2a8.
`any: [has-alt, aria-label, aria-labelledby, non-empty-title, presentational-role]`,
`none: [alt-space-value]`. **Applicability:** rendered `<img>` not hidden from assistive tech
(`aria-hidden` and `display:none` → NA), including images whose role was changed (role=button
still tested). **Facts:** DOM, ARIA role/name, focusability, visibility.

| # | input | out | checks |
|---|---|---|---|
| 1 | `<img src=x.png alt="Logo">` | P | any has-alt; none alt-space-value |
| 2 | `<img src=x.png>` | V | all five any checks, non-empty-title noAttr |
| 3 | `alt=""` | P | has-alt, presentational-role `{"role":"presentation"}` |
| 4 | `alt=" "`; `alt="&nbsp;"` | V | none alt-space-value only |
| 5 | `role="presentation"` / `role="none"` (no alt) | P | `{"role":"presentation"}` / `{"role":"none"}` |
| 6 | `aria-label="Logo"`; valid `aria-labelledby` | P | that check |
| 7 | `aria-labelledby="nope"` | V | |
| 8 | `title="Logo"` | P | non-empty-title |
| 9 | `aria-hidden="true"`; `display:none` | NA | |
| 10 | `role="presentation" tabindex="0"` | V | presentational-role `{"messageKey":"focusable","role":"img"}` |
| 11 | `role="none" aria-describedby="d"`; `role="presentation" aria-live="polite"` | V | `{"messageKey":"globalAria","role":"img"}` |
| 12 | `role="button"` no alt | V | |
| 13 | `alt="" title="Logo"` | P | has-alt, non-empty-title, presentational-role |
| 14 | `alt="" aria-label="Logo"` | P | has-alt, aria-label (role stays img) |
| 15 | `<a href=#><img src=x.png></a>` | V | |

## input-image-alt

critical; `cat.text-alternatives, wcag2a, wcag111, wcag412, section508, section508.22.a, TTv5,
TT7.a, EN-301-549, EN-9.1.1.1, EN-9.4.1.2, ACT, RGAAv4, RGAA-1.1.3`; WCAG 1.1.1, 4.1.2; ACT
59796f. `any: [non-empty-alt, aria-label, aria-labelledby, non-empty-title, implicit-label,
explicit-label]`. **Applicability:** rendered `<input type="image">`. `value` does not name it.

| # | input | out |
|---|---|---|
| 1 | `alt="Go"` | P non-empty-alt |
| 2 | no alt | V (all six; non-empty-alt noAttr, non-empty-title noAttr) |
| 3 | `alt=""` / `alt=" "` | V non-empty-alt emptyAttr |
| 4 | `aria-label`; `title` | P |
| 5 | `value="Go"` only | V |
| 6 | `<label for=i>Go</label>` | P explicit-label `{"explicitLabel":"Go"}` rel label |
| 7 | `<label>Go <input type=image></label>` | P implicit-label `{"implicitLabel":"Go Submit"}` |
| 8 | `display:none` | NA |

## object-alt

serious; `cat.text-alternatives, wcag2a, wcag111, section508, section508.22.a, EN-301-549,
EN-9.1.1.1, RGAAv4, RGAA-1.1.6`; WCAG 1.1.1; ACT 8fc3b6. `any: [aria-label, aria-labelledby,
non-empty-title, presentational-role]`. **Applicability:** rendered `<object data>` with **no
fallback content**: an object containing text or an `<img alt>` is NA; whitespace-only content
is still applicable; `<object>` without `data` is NA; the MIME type does not matter.
Observed (black-box: conformance/cases/object-alt/18-fallback-boxes.html, 19-roles.html,
20-roles-more.html): fallback content means any node inside the object that the browser gives a
box, so an empty `<span>`, a `<br>`, an `<img alt="">`, text hidden with `aria-hidden` and
content with `visibility:hidden` all make it NA, while comments, `<param>`, `<script>` and
`display:none` content do not; an object whose data loaded shows no fallback whatever it holds.
An object whose whole `role` value (trimmed, ASCII case ignored) is one of these is NA: alert,
article, banner, blockquote, caption, cell, code, columnheader, comment, complementary,
contentinfo, definition, deletion, directory, document, emphasis, feed, figure, form,
graphics-document, graphics-object, graphics-symbol, grid, gridcell, group, heading, insertion,
list, listitem, log, main, mark, marquee, math, menu, menubar, navigation, note, paragraph,
radiogroup, region, row, rowgroup, rowheader, scrollbar, search, sectionfooter, sectionheader,
separator, status, strong, subscript, suggestion, superscript, tab, table, tablist, tabpanel,
term, text, time, timer, tooltip, tree, treegrid. Every other role value keeps it: the DPUB
roles, widget roles such as link, button, textbox, option, meter, toolbar, dialog, img and
image, generic, none and presentation, unknown and empty values, and any multi-token value
(`role="heading img"`). Why this set is unexplained (open question).

| # | input | out |
|---|---|---|
| 1 | `<object data=x.swf type=application/x-shockwave-flash></object>` | V (4 checks, title noAttr) |
| 2 | `<object data=x.swf>Fallback text</object>` | NA |
| 3 | `aria-label`; `aria-labelledby`; `title` | P |
| 4 | `role=presentation` / `role=none` | P presentational-role role data |
| 5 | no data attribute | NA |
| 6 | `data=x.png type=image/png`, empty | V |
| 7 | containing `<img alt=Pic>` | NA |
| 8 | content `   ` | V |
| 9 | `display:none` | NA |

## role-img-alt

serious; `cat.text-alternatives, wcag2a, wcag111, section508, section508.22.a, TTv5, TT7.a,
EN-301-549, EN-9.1.1.1, ACT, RGAAv4, RGAA-1.1.1`; ACT 23a2a8. `any: [aria-label,
aria-labelledby, non-empty-title]`. **Applicability:** rendered, not aria-hidden elements with
`role="img"` or `role="image"`, excluding `<img>` and `<svg>` (those belong to image-alt and
svg-img-alt). Inner text does not name it.

| # | input | out |
|---|---|---|
| 1 | `<div role=img></div>` | V (title noAttr) |
| 2 | `aria-label="Pic"`; valid `aria-labelledby`; `title` | P |
| 3 | `<div role=img>Pic text</div>` | V |
| 4 | `<span role=image>` | V |
| 5 | `aria-label=""` | V |
| 6 | `aria-hidden`; `display:none`; `<svg role=img>`; `<img role=img>` | NA |

## svg-img-alt

serious; `cat.text-alternatives, wcag2a, wcag111, section508, section508.22.a, TTv5, TT7.a,
EN-301-549, EN-9.1.1.1, ACT, RGAAv4, RGAA-1.1.5`; ACT 7d6734. `any: [svg-non-empty-title,
aria-label, aria-labelledby, non-empty-title]`. **Applicability:** rendered `<svg>` whose
explicit role is `img`, `image`, `graphics-document` or `graphics-symbol`, not aria-hidden.

| # | `<svg … width=10 height=10>` | out |
|---|---|---|
| 1 | `role=img` | V svg-non-empty-title noTitle, …, non-empty-title noAttr |
| 2 | `role=img aria-label=Pic`; `aria-labelledby` | P |
| 3 | `<title>Pic</title>` child | P svg-non-empty-title |
| 4 | `<title></title>` / `<title>  </title>` | V emptyTitle |
| 5 | `title="Pic"` attribute | P non-empty-title |
| 6 | no role; `aria-hidden` | NA |
| 7 | `graphics-document`; `graphics-symbol`; `role=image` | V noTitle |
| 8 | only a `<text>` child; `<g><title>Pic</title></g>` | V noTitle |

## server-side-image-map

minor; `cat.text-alternatives, wcag2a, wcag211, section508, section508.22.f, TTv5, TT4.a,
EN-301-549, EN-9.2.1.1, RGAAv4, RGAA-1.1.4`; WCAG 2.1.1. `none: [exists]`. **Applicability:**
rendered `<img ismap>` (with or without a link). `<input type=image ismap>` and hidden images
NA. **Outcome:** always **incomplete** (needs review), impact `minor`; never pass or fail.

| # | input | out |
|---|---|---|
| 1 | `<a href=/m><img src=x.png alt=m ismap></a>` | I none:exists |
| 2 | `<img ismap>` without link | I |
| 3 | no ismap; `usemap` | NA |
| 4 | `ismap` + `display:none` | NA |
| 5 | `<input type=image ismap>` | NA |

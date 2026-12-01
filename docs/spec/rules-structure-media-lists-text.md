# list, listitem, definition-list, dlitem, p-as-heading, blink, marquee, duplicate-id-aria

Notation: rules-visual-00-conventions.md. Inputs are `<body>` content.

## list

serious; `cat.structure, wcag2a, wcag131, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-9.3.1`; WCAG
1.3.1. `none: [only-listitems]`. **Applicability:** `<ul>` and `<ol>` whose role is still the
native list role (an explicit `role`, even `role="list"`, removes them: NA; `<menu>` NA).
**Check `only-listitems`** fires when a rendered child is not allowed. Allowed: `<li>` with no
role or with `role=listitem`; any element with `role=listitem`; `<script>`, `<template>`;
hidden children (`display:none`) are ignored; `aria-hidden` children are not ignored for others.
Disallowed: other elements, `<li>` with another role (`role=none`), and non-whitespace text.
Data: `{"values":"<list>"}` — the distinct offenders in document order joined by `", "`, an
element written by tag name, a role-bearing element as `[role=<role>]`, text as `#text`
(`"p, div, span, #text"`). relatedNodes: every offending element (duplicates included, text
nodes excluded). Option `validNodeNames`, `validRoles`, `divGroups` (public docs).

| # | body | out | data |
|---|---|---|---|
| 1 | `<ul><li>a</li></ul>`; `<ul></ul>` | P | |
| 2 | `<ul><p>a</p></ul>` | V | `"p"` rel p |
| 3 | `<ol><div>a</div></ol>` | V | `"div"` |
| 4 | `<ul>text<li>a</li></ul>` | V | `"#text"`, no rel |
| 5 | `<ul><script></script><template></template><li>` | P | |
| 6 | `<ul><li role="none">` | V | `"[role=none]"` |
| 7 | `<ul><div role="listitem">` | P | |
| 8 | `<div role="list"><div>`; `<ul role="presentation"><p>`; `<ul role="list"><p>`; `<menu><li>` | NA | |
| 9 | hidden `<p>` child + li | P | |
| 10 | `<ul><li aria-hidden="true">x</li><p>y</p></ul>` | V | `"p"` |
| 11 | p, div, span, text, p, li | V | `"p, div, span, #text"`, rel 4 elements |
| 12 | `<ol>` with `div[role=button]`, `div[role=none]` | V | `"[role=button], [role=none]"` |

**Facts:** DOM children incl. text, ARIA roles, visibility.

## listitem

serious; same tags as list; WCAG 1.3.1. `any: [listitem]`. **Applicability:** `<li>` without
an explicit role (`<li role=menuitem>` NA). **Check:** passes when the parent element is a `ul`,
`ol` or `menu` (native role intact or `role=list`), an element with `role="list"`, or a list
whose role was removed by `role=none`/`presentation`. Fails with data null when the parent is
not a list at all; fails with `{"messageKey":"roleNotValid"}` when the parent `ul`/`ol` has some
other explicit role (`menu`, `tablist`, `group`).

| # | body | out | data |
|---|---|---|---|
| 1 | in `<ul>`, `<ol>`, `<menu>`, `<ul role=list>`, `<div role=list>`, `<ul role=none>` | P | |
| 2 | orphan `<li>`; `<div><li>`; `<dl><li>` | V | null |
| 3 | `<ul role="menu"><li>`; `role="tablist"`; `role="group"` | V | roleNotValid |
| 4 | `<li role="menuitem">` orphan | NA | |

## definition-list

serious; `cat.structure, wcag2a, wcag131, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-9.3.3`.
`none: [structured-dlitems, only-dlitems]`. **Applicability:** `<dl>` without an explicit role.
- `only-dlitems` fires for a rendered child that is not `dt`, `dd`, `div` (as a group wrapper
  without role), `script` or `template`, or for non-whitespace text; inside a `div` group the
  grandchildren are checked the same way and reported as `div > p`. A `div` with a role is an
  offender (`[role=list]`). `dt role=listitem` was accepted. Data `{"values":…}` as for list.
- `structured-dlitems` fires when the `dt`/`dd` sequence is malformed: a `dd` with no preceding
  `dt`, or a `dt` with no following `dd` (`<dl><dd>`, `<dl><dt>`, `<dl><dd><dt>`). Data null.

| # | body | out | data |
|---|---|---|---|
| 1 | `<dl><dt>T</dt><dd>D</dd></dl>`; `<dl></dl>`; `<dl><div><dt><dd></div></dl>` | P | |
| 2 | `<dl><p>x</p><dt><dd></dl>` | V | `"p"` rel p |
| 3 | `<dl><div role="list"><dt><dd></div></dl>` | V | `"[role=list]"` |
| 4 | `<dl>loose text<dt><dd></dl>` | V | `"#text"` |
| 5 | script + template + dt + dd; hidden `<p>` child | P | |
| 6 | `<dl role="list">`; `<dl role="presentation">` | NA | |
| 7 | `<dl><dd>D</dd></dl>`; `<dl><dt>T</dt></dl>`; dd before dt | V | structured-dlitems |
| 8 | `<dl><p>a</p><span>b</span><dt><dd></dl>` | V | `"p, span"` |
| 9 | `<dl><div><dt>T</dt><p>x</p></div></dl>` | V | `"div > p"` rel p |

## dlitem

serious; same tags as definition-list. `any: [dlitem]`, data null. **Applicability:** `<dt>`
and `<dd>` without an explicit role. **Check:** passes when the parent is a `<dl>`, or a `<div>`
(with no role or a presentational role) whose parent is a `<dl>`. Observed oddity: the `<dl>`
may carry `role="list"` or `role="presentation"` and still pass; `role="group"` fails.

| # | body | out |
|---|---|---|
| 1 | `<dl><dt>T</dt><dd>D</dd></dl>` | P, P |
| 2 | `<dt>T</dt><dd>D</dd>` | V, V |
| 3 | `<dl><div><dt>…`; `<dl><div role="presentation"><dt>` | P |
| 4 | `<dl><div><div><dt>` | V |
| 5 | `<dl role="list"><dt>`; `<dl role="presentation"><dt>` | P |
| 6 | `<dl role="group"><dt>` | V |
| 7 | `<div><dt role="term">` | NA |
| 8 | `<div role="list"><dd>` | V |

## p-as-heading

serious; `cat.semantics, wcag2a, wcag131, EN-301-549, EN-9.1.3.1, RGAAv4, RGAA-9.1.3,
experimental` (off by default). `all: [p-as-heading]`, data null. Options `margins`
(default four margins: weight 150 + italic, weight 150 + size 1.15, italic + size 1.15,
size 1.4), `passLength` 1, `failLength` 0.5.
**Applicability:** a `<p>` without an explicit role, in the accessibility tree (`aria-hidden`
on it or an ancestor → NA), whose `textContent` is not blank and holds **at most one run of
sentence punctuation** `. ! ? : ;` (`One. Two` applies, `One. Two.`, `a.b.c`, `x: y;`,
`10:30 today.` → NA; a run is consecutive marks, so `One?!` and `One..` count once; `,`, `…`,
`。` and full-width marks are not marks; hidden descendants' text counts, comments do not), with
a **later `<p>` sibling** whose `textContent` is not blank (other elements may stand between:
`p, div, p` and `p, h2, p` apply; a `p` nested in a later sibling does not count; none → NA).
The candidate is compared with its *next* `<p>` sibling, the first later one, which may be
empty or hidden (an empty one makes the ratio infinite → pass). The next paragraph's own
sentences do not matter. Real pages: most body paragraphs are prose of several sentences and
are NA (cases 23*, 24*, 26*, 27*).
**Check (observed):** compare the candidate with the next paragraph. Styling: weight = computed
font-weight (where the whole text is inside `<b>`/`<i>`/a sized span, the inner style counts),
italic, size = font-size ratio. A margin is met when every property it names is exceeded:
weight difference **strictly greater** than 150 (550 vs 400 does not count, 600 does); size
ratio **strictly greater** than the factor, with sizes apparently taken as whole pixels
(16→22.4/22.5px passes, 23px fails; base 20px: 28px = 1.4 passes, 29px fails; 18.5px bold at 16px
passes, 19px fails). If no margin is met → pass. If one is met, compare text lengths L =
candidate/next: L > `passLength` (1) → pass; L ≤ `failLength` (0.5) → fail; otherwise
incomplete. Bold alone and italic alone never fail. A next paragraph equally styled → pass.
A would-be failure is incomplete when the candidate's **previous `<p>` sibling** (any, hidden or
empty, other elements between allowed) meets no margin against the candidate: 30px after 30px
or after 22px → I, after 21px → V; bold+italic after bold → I.

| # | body (LONG = a ~90-character plain `<p>`) | out |
|---|---|---|
| 1 | `<p><b>Heading</b></p>` + LONG; `font-weight:bold` p + LONG; italic only | P |
| 2 | `font-size:24px` p + LONG; sizes 23, 23.5, 26, 30px | V |
| 3 | sizes 19-22.5px + LONG | P |
| 4 | bold+italic; weight 600+italic; `<b><i>` covering all | V |
| 5 | weight 550 + italic | P |
| 6 | bold + 18.5px / 19px / 20px | P / V / V |
| 7 | italic + 18.4px / 19px | P / V |
| 8 | bold p last on page; bold p followed by bold p; bold followed by `<div>` | P, P, NA |
| 9 | 24px `Heading text here` + `Short para here..` (L≈1) | I |
| 10 | 24px `Heading` + `Short paragraph!` (L≈0.44) | V |
| 11 | 24px `Heading 12` + `Short paragraph!` (L≈0.63) | I |
| 12 | 40px heading 11 chars + 10-char p (L 1.1) | P |
| 13 | 40px 26 chars + 52 chars (L 0.5) / + 51 chars (0.51) | V / I |
| 14 | `<p><span style="font-size:30px">Heading</span></p>` + LONG | V |
| 15 | inside `<blockquote>` with LONG after | I (ambiguous) |
| 16 | next p also 30px | P |
| 17 | `<p role="heading" aria-level="2">`; empty 30px p | NA |
| 18 | `One. Two.`; `One! Two?`; `Version 1.5 is here.`; 30px `One. Two.` + LONG | NA |
| 19 | `One. Two`; `One... Two`; `One… Two。` + LONG | P |
| 20 | 30px heading, `<div>`, LONG; heading, `<h2>`, LONG | V |
| 21 | 30px heading, empty `<p>`, LONG; heading, `<div>`, `<p>Short</p>`, LONG | P |
| 22 | heading followed by `<div>` holding LONG | NA |

**Facts:** DOM siblings, Styles (font-weight, font-style, font-size) of the p and its text
descendants, text lengths.

## blink and marquee

blink: serious; `cat.time-and-media, wcag2a, wcag222, section508, section508.22.j, TTv5, TT2.b,
EN-301-549, EN-9.2.2.2, RGAAv4, RGAA-13.8.1`; WCAG 2.2.2. marquee: serious; `cat.parsing,
wcag2a, wcag222, TTv5, TT2.b, EN-301-549, EN-9.2.2.2, RGAAv4, RGAA-13.8.1`.
Both: `none: [is-on-screen]`, data null. **Applicability:** every `<blink>` / `<marquee>`
element, hidden or not (CSS `text-decoration:blink` is not covered). **Check `is-on-screen`**
fires when the element is rendered on screen with a non-zero box; `display:none`, a hidden
ancestor or a position far off-screen → pass. `aria-hidden` does not matter. Observed
difference: an empty `<blink>` fails but an empty `<marquee>` passes (marquee has no
intrinsic size when empty). **Facts:** DOM, Boxes, Visibility.

| # | body | blink | marquee |
|---|---|---|---|
| 1 | `<X>Hi</X>` | V | V |
| 2 | `display:none` / inside hidden div / `left:-9999px` | P / P / P | P / untested / untested |
| 3 | `<X></X>` | V | P |
| 4 | `aria-hidden="true"` | V | V |
| 5 | no element; `text-decoration:blink` p | NA | NA |
| 6 | `<marquee scrollamount="0">x</marquee>` | | V |

## duplicate-id-aria

critical; `cat.parsing, wcag2a, wcag412, EN-301-549, EN-9.4.1.2, RGAAv4, RGAA-8.2.1`; WCAG
4.1.2; ACT 3ea0c8. `any: [duplicate-id-aria]`. **Applicability:** elements whose `id` is
referenced by an ID-reference attribute: `aria-labelledby`, `aria-describedby`,
`aria-controls`, `aria-activedescendant` (other ARIA ID-reference attributes were not tested and
presumably behave the same), or a
`<label for>`. Only the **first** element with a given id in tree order is a node; unreferenced
duplicates are NA. Hidden elements are included. **Check:** passes when the id is unique.
Data: the id value as a string (`"a"`). On a duplicate the outcome is **incomplete** (needs
review, never violation), relatedNodes = all other elements sharing the id.

| # | body | out | data / rel |
|---|---|---|---|
| 1 | `<span id="a">` + `<button aria-labelledby="a">` | P | `"a"` |
| 2 | two `span#a` + `aria-labelledby="a"` | I | `"a"` rel second span |
| 3 | two `span#a`, unreferenced | NA | |
| 4 | `<label for="i">` + two `input#i` | I | `"i"` |
| 5 | `aria-describedby="a b"`, `#a` unique, `#b` twice | P (a) + I (b) | |
| 6 | `aria-controls` duplicate; `aria-activedescendant` duplicate | I | |
| 7 | duplicate hidden with `display:none` | I | |
| 8 | three `span#a` | I | rel second and third |

**Facts:** DOM ids and IDREF attributes (all trees, including hidden elements).

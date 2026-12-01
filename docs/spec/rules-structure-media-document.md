# Document rules: document-title, html-has-lang, html-lang-valid, html-xml-lang-mismatch, valid-lang, meta-refresh, bypass

Notation: rules-visual-00-conventions.md. For the `<html>`-level rules the full document is
given as `html attrs | head | body`.

## document-title

serious; `cat.text-alternatives, wcag2a, wcag242, TTv5, TT12.a, EN-301-549, EN-9.2.4.2, ACT,
RGAAv4, RGAA-8.5.1`; WCAG 2.4.2 Page Titled; ACT 2779a5. `any: [doc-has-title]`, data null.
**Applicability:** one node per document, the `<html>` element. **Check:** passes when the
document's title (the text of the first HTML `<title>` element in tree order, whitespace
collapsed and trimmed, i.e. `document.title`) is non-empty. **Facts:** Document.

| # | head / body | out |
|---|---|---|
| 1 | `<title>t</title>` | P |
| 2 | no title | V |
| 3 | `<title></title>`; `<title>   </title>` | V |
| 4 | no head title, `<title>Body</title>` in body | P |
| 5 | only `<svg><title>s</title></svg>` | V |
| 6 | `<title></title><title>Second</title>` | V (first title wins) |

## html-has-lang

serious; `cat.language, wcag2a, wcag311, TTv5, TT11.a, EN-301-549, EN-9.3.1.1, ACT, RGAAv4,
RGAA-8.3.1`; WCAG 3.1.1; ACT b5c3f8. `any: [has-lang]`. **Applicability:** the `<html>`
element. **Check:** passes when `lang` is non-empty after trimming (validity is not judged
here). Fail data: `{"messageKey":"noLang"}` when lang is absent/empty/whitespace and there is no
xml:lang; `{"messageKey":"noXHTML"}` when only `xml:lang` is present (an HTML document needs
`lang`). Option `attributes` (default `['lang','xml:lang']`).

| # | html attrs | out | data |
|---|---|---|---|
| 1 | `lang="en"` | P | |
| 2 | none | V | noLang |
| 3 | `lang=""`, `lang=" "` | V | noLang |
| 4 | `xml:lang="en"` | V | noXHTML |
| 5 | `lang="zz-invalid"` | P | |
| 6 | none, `<body lang="en">` | V | noLang |

## html-lang-valid

serious; `cat.language, wcag2a, wcag311, TTv5, TT11.a, EN-301-549, EN-9.3.1.1, ACT, RGAAv4,
RGAA-8.4.1`; WCAG 3.1.1; ACT bf051a. `none: [valid-lang]`. **Applicability:** `<html>` with a
non-empty `lang` (empty → NA). **Check `valid-lang`** fires when any of the checked attributes
(`lang`, `xml:lang`) has an invalid value. Validity (observed): split on `-`; the **primary
subtag** must be a known language code, compared case-insensitively; subtags after the first
are not validated; `_` is not a separator; grandfathered `i-` tags and `x-` private-use tags are
invalid; `und` and three-letter codes such as `tlh` are valid. Data when firing: an array of
strings, one per bad attribute, `["lang=\"xyz\""]` / `["xml:lang=\"qqq\""]` (attribute name,
`=`, the value in double quotes). Options `attributes`, `value` (list of valid primary codes).
The code list is ISO 639 (two- and three-letter) as published in the IANA language subtag
registry; implementers should build it from that registry, not from any copy in axe-core.

| # | html lang | out | data |
|---|---|---|---|
| 1 | `en`, `en-US`, `EN`, `en-zzzzzzzzz`, `tlh`, `und` | P | |
| 2 | `xyz` | V | `["lang=\"xyz\""]` |
| 3 | `english`, `en_US`, `zz-US`, `i-klingon`, `x-private` | V | `["lang=\"<value>\""]` |
| 4 | `""` | NA | |
| 5 | `lang="en" xml:lang="qqq"` | V | `["xml:lang=\"qqq\""]` |

## html-xml-lang-mismatch

moderate; `cat.language, wcag2a, wcag311, EN-301-549, EN-9.3.1.1, ACT, RGAAv4, RGAA-8.3.1`;
WCAG 3.1.1; ACT 5b7ae0. `all: [xml-lang-mismatch]`, data null. **Applicability:** `<html>` with
both `lang` and `xml:lang`, both non-empty and valid (an invalid or empty `xml:lang` → NA).
**Check:** passes when the primary subtags match case-insensitively (regions may differ).

| # | html attrs | out |
|---|---|---|
| 1 | `lang="en" xml:lang="en"` | P |
| 2 | `lang="en-US" xml:lang="en-GB"` | P |
| 3 | `lang="EN" xml:lang="en"` | P |
| 4 | `lang="en" xml:lang="fr"` | V |
| 5 | only `lang` | NA |
| 6 | `xml:lang="qqq"`; `xml:lang=""` | NA |

## valid-lang

serious; `cat.language, wcag2aa, wcag312, TTv5, TT11.b, EN-301-549, EN-9.3.1.2, ACT, RGAAv4,
RGAA-8.8.1`; WCAG 3.1.2 Language of Parts; ACT de46e4. `none: [valid-lang]` (same check and
data format as html-lang-valid). **Applicability:** elements other than `<html>` with a `lang`
or `xml:lang` attribute, rendered and not aria-hidden. **Observed:** an invalid value on an
element **without text content** (empty or whitespace-only) passes; an `<img alt>` counts as
having text; `lang=""` passes.

| # | body | out | data |
|---|---|---|---|
| 1 | `<p lang="fr">Bonjour</p>`; `<p lang="pt-BR">` | P | |
| 2 | `<p lang="xyz">Text</p>` | V | `["lang=\"xyz\""]` |
| 3 | `<p xml:lang="xyz">Text</p>` | V | `["xml:lang=\"xyz\""]` |
| 4 | `<p lang="">Text</p>` | P | |
| 5 | `<p lang="xyz"></p>`; content `  ` | P | |
| 6 | `display:none` / `aria-hidden="true"` with invalid lang | NA | |
| 7 | `<p>Text <span lang="english">word</span></p>` | V (span) | |
| 8 | `<img src=x.png alt=Pic lang=xyz>` | V | |
| 9 | page with only `<html lang>` | NA | |

## meta-refresh

critical; `cat.time-and-media, wcag2a, wcag221, TTv5, TT8.a, EN-301-549, EN-9.2.2.1, RGAAv4,
RGAA-13.1.2`; WCAG 2.2.1 Timing Adjustable; ACT bc659a, bisz58. `any: [meta-refresh]`.
**Applicability:** `<meta http-equiv="refresh">` with a `content` attribute, in head or body.
The attribute value is matched case-sensitively in practice: `http-equiv="REFRESH"` was NA.
**Check:** parse the delay as the leading number of `content` (spaces trimmed, decimals
allowed, anything after `;` ignored). Passes when the content is not a valid delay (`abc`,
empty, negative), when delay ≤ `minDelay`, or when `maxDelay` is a number and delay >
`maxDelay`. **Observed defaults for this rule:** `minDelay 0` and `maxDelay 72000` (WCAG's
20-hour exception, as the public help page and the 4.5.0 changelog describe it). Both bounds
behave the same at the edge: a delay equal to the bound is not exempt, so 72000 itself fails and
72000.5 passes; the URL part plays no role. Data `{"redirectDelay":n}` whenever a delay was
parsed (pass or fail); null otherwise. Options via configure: `{minDelay, maxDelay}`, each a
number or `false`. A configured options object replaces the defaults as a whole: configuring
only `{minDelay:0}` drops the upper bound, so 72001 then fails. **Facts:** Document (meta
elements anywhere).

| # | content | out | data |
|---|---|---|---|
| 1 | `0; url=/x` | P | `{"redirectDelay":0}` |
| 2 | `5`; `5; url=/x` | V | 5 |
| 3 | `20; url=/x`; `7200`; `7201`; `72000; url=/x` | V | the delay |
| 3a | `1`, `71999`, `71999.9`, `72000`, each with and without `; url=/x` | V | the delay |
| 3b | `72000.5`, `72001`, `100000`, each with and without `; url=/x` | P | the delay |
| 3c | `0.5; url=/x` | V | 0.5 |
| 4 | `1.5`; ` 3 ; url=/x` | V | 1.5; 3 |
| 5 | `abc`; `""`; `-1` | P | null |
| 6 | meta in body, `5` | V | 5 |
| 7 | `http-equiv="REFRESH" content="5"` | NA | |
| 8 | `3` with `{minDelay:false,maxDelay:false}` | V | 3 |
| 9 | `20` with `{minDelay:0,maxDelay:10}` | P | 20 |
| 10 | `3` with `{minDelay:5,maxDelay:false}` | P | 3 |
| 11 | `72001; url=/x` with `{maxDelay:false}`, `{minDelay:0}` or `{maxDelay:80000}` | V | 72001 |
| 12 | `80000; url=/x` with `{maxDelay:80000}`; `7200; url=/x` with `{maxDelay:7200}` | V | the delay |
| 13 | `7201; url=/x` with `{maxDelay:7200}` | P | 7201 |
| 14 | `0; url=/x` with `{minDelay:false}` | V | 0 |

(`content="0"` alone reloads the page immediately, so it could not be recorded.)

## bypass

serious; `cat.keyboard, wcag2a, wcag241, section508, section508.22.o, TTv5, TT9.a, EN-301-549,
EN-9.2.4.1, RGAAv4, RGAA-12.7.1`; WCAG 2.4.1 Bypass Blocks; ACT cf77f2, 047fe0, b40fd1, 3e12e1,
ye5d6e. `any: [internal-link-present, header-present, landmark]`. **Applicability:** the
`<html>` element of a page that contains at least one `<a href>` (pages without links are NA).
**Checks:**
- `internal-link-present`: a link whose `href` is a same-page fragment with a non-empty id
  (`#c`); the target need not exist or be visible; `href="#"` does not count.
- `header-present`: a rendered, non-aria-hidden heading (h1-h6 or `role=heading`) with its
  heading role intact (`role=none` on h1 disqualifies). relatedNodes = the heading(s).
- `landmark`: a rendered `main` / `role=main`. relatedNodes = it. `nav` or a labelled `section`
  does not count.
**Outcome:** pass if any check passes; otherwise **incomplete** (never violation), listing all
three checks with null data. **Facts:** DOM, ARIA roles, visibility.

| # | body | out |
|---|---|---|
| 1 | `<p>Hello</p>`; `<h1>`; `<main>`; `role=main`; labelled section; iframe only | NA (no links) |
| 2 | `<a href="#c">Skip</a><div id="c">` | P internal-link-present |
| 3 | skip link to a missing or `display:none` target; skip link at end | P |
| 4 | two external links only | I |
| 5 | link + `<h1>` / `<h6>` / `role=heading` | P header-present rel heading |
| 6 | link + `<main>` / `role=main` | P landmark rel it |
| 7 | link + hidden h1 / `aria-hidden` h1 / `<h1 role="none">` / hidden main / `<nav>` only | I |
| 8 | `<a href="#">top</a>` only | I |
| 9 | `<nav><a href="#x">` with `#x` present | P |
| 10 | `<a>` without href only | NA |

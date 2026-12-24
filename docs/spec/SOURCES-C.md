# Sources used by spec author C (visual, geometry, document-structure and media rules)

Retrieval date for every item: 2026-11-29. "Fetched" means the document was downloaded and
read during this work; "cited" means it is named as the normative reference an implementer
should read, and was relied on only for public, standard definitions.

No implementation source of axe-core was opened: nothing under `lib/` or `locales/` of the
repository, no `axe.js` / `axe.min.js` content beyond injecting `require('axe-core').source`
into a page, no source maps and no GitHub blob views of source files. No code was copied from
any source. Help and message strings of rules and checks were stripped from every recorded
result by the recorder and are not reproduced.

## axe-core public documentation and declarations (MPL-2.0 package, read as documentation)

| Source | URL | Use | How |
|---|---|---|---|
| Rule descriptions, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/rule-descriptions.md | rule ids, impacts, tags, ACT rule ids, which rules are experimental/deprecated | fetched |
| Check options, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/check-options.md | check ids and option names/defaults (color-contrast, link-in-text-block, target-size, target-offset, meta-viewport, meta-refresh, css-orientation-lock, no-autoplay-audio, valid-lang, has-lang, p-as-heading, avoid-inline-spacing, invalid-children) | fetched |
| API documentation, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/doc/API.md | `axe.configure` check options, `allowedOrigins`, result structure | fetched |
| Changelog, v4.14.1 | https://raw.githubusercontent.com/dequelabs/axe-core/v4.14.1/CHANGELOG.md | history of scrollable-region-focusable behaviour (visible content, native controls, tabindex -1 review) | fetched |
| TypeScript declarations | `tools/blackbox/node_modules/axe-core/axe.d.ts` (axe-core 4.14.1 from npm) | searched for option names only | read |
| Deque University, target-size 4.14 | https://dequeuniversity.com/rules/axe/4.14/target-size | confirmation of the unobscured-area and 24px-circle model | fetched (summary only) |
| Deque University rule pages (others) | https://dequeuniversity.com/rules/axe/4.14/<rule-id> | linked from rule-descriptions; not needed beyond the above | cited |

## Black-box behaviour

| Source | Detail |
|---|---|
| axe-core 4.14.1 from npm, run in headless Chromium via Playwright 1.65.1 (Chrome Headless Shell 159), viewport 1280×900 | `tools/blackbox/record.mjs` and a throwaway batch runner under `tools/blackbox/tmp/` (same stripping of human-readable strings, plus `axe.configure` and per-frame injection) |
| Inputs | about 520 HTML cases written by author C, summarised in the rule chapters |
| `axe.getRules()` | used for rule tags only (descriptions/help discarded) |

## Standards and other public references

| Source | URL | Use | How |
|---|---|---|---|
| WCAG 2.2 | https://www.w3.org/TR/WCAG22/ | success criteria named per rule; definitions of contrast ratio and relative luminance | cited |
| Understanding SC 1.4.3 Contrast (Minimum) | https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html | large-text thresholds 18pt / 14pt bold, 4.5:1 and 3:1 | cited |
| Understanding SC 1.4.6 Contrast (Enhanced) | https://www.w3.org/WAI/WCAG22/Understanding/contrast-enhanced.html | 7:1 / 4.5:1 | cited |
| Understanding SC 2.5.8 Target Size (Minimum) | https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html | 24×24 CSS px, spacing circle exception, inline and essential exceptions | cited |
| Understanding SC 1.4.1 Use of Color; technique G183; failure F73 | https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html, https://www.w3.org/WAI/WCAG22/Techniques/general/G183, https://www.w3.org/WAI/WCAG22/Techniques/failures/F73 | 3:1 link-to-text contrast and non-colour cues | cited |
| Understanding SC 1.4.12 Text Spacing | https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html | 1.5 line height, 0.12em letter, 0.16em word spacing | cited |
| Understanding SC 1.3.4 Orientation, 1.4.4 Resize Text, 2.1.1 Keyboard, 2.2.1 Timing Adjustable, 2.2.2 Pause Stop Hide, 2.4.1 Bypass Blocks, 2.4.2 Page Titled, 3.1.1, 3.1.2, 1.1.1, 1.2.1, 1.2.2, 1.3.1, 1.4.2, 4.1.2 | https://www.w3.org/WAI/WCAG22/Understanding/ | SC mapping per rule | cited |
| W3C ACT Rules | https://act-rules.github.io/rules/ (ids afw4f7, 09o5cg, 24afc2, 9e45ec, 78fd32, b33eff, 0ssw9k, b4f0c3, c487ae, 2eb176, afb423, cf77f2, 047fe0, b40fd1, 3e12e1, ye5d6e, 2779a5, 3ea0c8, akn7bn, 4b1c6c, cae760, b5c3f8, bf051a, 5b7ae0, 23a2a8, 59796f, bc659a, bisz58, 80f0bf, 8fc3b6, 7d6734, a25f45, d0f69e, de46e4, eac66b) | rule mapping; their W3C-licensed test cases are suitable conformance fixtures | cited |
| CSS 2.1 Appendix E, elaborate description of stacking contexts | https://www.w3.org/TR/CSS21/zindex.html | paint order model for background and obscuring | cited |
| CSS Backgrounds and Borders 3, shadow blur | https://www.w3.org/TR/css-backgrounds-3/#shadow-blur | blur radius = 2 × Gaussian standard deviation (explains the halving in the shadow outline rule) | cited |
| CSS Text Decoration 3 (text-shadow) | https://www.w3.org/TR/css-text-decor-3/#text-shadow-property | shadow syntax | cited |
| CSS Color 4 | https://www.w3.org/TR/css-color-4/ | sRGB conversion of modern colour syntaxes | cited |
| Compositing and Blending 1 | https://www.w3.org/TR/compositing-1/ | simple alpha compositing used for translucent colours | cited |
| CSS Transforms 1 / 2 | https://www.w3.org/TR/css-transforms-1/, https://www.w3.org/TR/css-transforms-2/ | rotate(), matrix(), rotate property, angle units | cited |
| Media Queries 4 | https://www.w3.org/TR/mediaqueries-4/#orientation | orientation feature | cited |
| HTML Living Standard | https://html.spec.whatwg.org/ | `meta http-equiv=refresh` content parsing, `meta name=viewport`, `document.title`, `track kind` default, media fragments behaviour, dl/ul/ol content models | cited |
| Media Fragments URI 1.0 | https://www.w3.org/TR/media-frags/ | `#t=start,end` | cited |
| IANA Language Subtag Registry; BCP 47 | https://www.iana.org/assignments/language-subtag-registry, https://www.rfc-editor.org/info/bcp47 | source for the valid primary language list | cited |
| WAI-ARIA 1.2 | https://www.w3.org/TR/wai-aria-1.2/ | roles named in applicability (list, listitem, img, graphics-*) | cited |

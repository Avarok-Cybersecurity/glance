# Rules metadata (all 105 rules of 4.14.1)

Columns:
- **#**: registry order (the order of `getRules()` and of results; `results-semantics.md`).
- **impact**: the rule's impact, i.e. the impact of its failing nodes and of all its checks.
  Source: the published rule list (`doc/rule-descriptions.md`), confirmed in black-box runs for
  `image-alt`, `label`, `color-contrast`, `region`, `frame-tested`.
- **default**: `enabled` from `getRules()` (runs in a bare `run()`).
- **MVP**: returned by `getRules(['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa'])`.
- **summary**: our own one-line description; the reference package's `description`/`help`
  strings are localisable text and are not reproduced.
- **tags**, **ACT**: exactly as returned by `getRules()` (tag order matters: it is the order of
  `tags` in results). ACT ids are W3C ACT rule ids (act-rules.github.io).

Disabled rules are of three kinds: tagged `experimental`, tagged `deprecated`, or disabled without
either tag (`color-contrast-enhanced`, `identical-links-same-purpose`, `meta-refresh-no-exceptions`,
`target-size`). See `options-run.md` for how tags select them.

| # | id | impact | default | MVP | summary | tags | ACT |
|---|---|---|---|---|---|---|---|
| 1 | `accesskeys` | serious | yes |  | No two elements share the same accesskey value | cat.keyboard best-practice |  |
| 2 | `area-alt` | critical | yes | yes | Each linked area of an image map has a text alternative | cat.text-alternatives wcag2a wcag244 wcag412 section508 section508.22.a TTv5 TT6.a EN-301-549 EN-9.2.4.4 EN-9.4.1.2 ACT RGAAv4 RGAA-1.1.2 | c487ae |
| 3 | `aria-allowed-attr` | critical | yes | yes | ARIA attributes used are permitted for the element's role | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 5c01ea |
| 4 | `aria-allowed-role` | minor | yes |  | An explicit role is one the HTML element may carry | cat.aria best-practice |  |
| 5 | `aria-braille-equivalent` | serious | yes | yes | Braille label/roledescription attributes are accompanied by non-braille equivalents | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 |  |
| 6 | `aria-command-name` | serious | yes | yes | Elements with role button, link or menuitem have an accessible name | cat.aria wcag2a wcag412 TTv5 TT6.a EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.9.1 | 97a4e1 |
| 7 | `aria-conditional-attr` | serious | yes | yes | ARIA attributes whose use the role restricts are used as that role allows | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 5c01ea |
| 8 | `aria-deprecated-role` | minor | yes | yes | No deprecated ARIA role is used | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 674b10 |
| 9 | `aria-dialog-name` | serious | yes |  | dialog and alertdialog elements have an accessible name | cat.aria best-practice |  |
| 10 | `aria-hidden-body` | critical | yes | yes | The body element is not aria-hidden | cat.aria wcag2a wcag131 wcag412 EN-301-549 EN-9.1.3.1 EN-9.4.1.2 RGAAv4 RGAA-10.8.1 |  |
| 11 | `aria-hidden-focus` | serious | yes | yes | aria-hidden content is neither focusable nor contains focusable elements | cat.name-role-value wcag2a wcag412 TTv5 TT6.a EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-10.8.1 | 6cfa84 |
| 12 | `aria-input-field-name` | serious | yes | yes | ARIA text-entry and selection widgets have an accessible name | cat.aria wcag2a wcag412 TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.1.1 | e086e5 |
| 13 | `aria-meter-name` | serious | yes | yes | Elements with role meter have an accessible name | cat.aria wcag2a wcag111 EN-301-549 EN-9.1.1.1 RGAAv4 RGAA-11.1.1 |  |
| 14 | `aria-progressbar-name` | serious | yes | yes | Elements with role progressbar have an accessible name | cat.aria wcag2a wcag111 EN-301-549 EN-9.1.1.1 RGAAv4 RGAA-11.1.1 |  |
| 15 | `aria-prohibited-attr` | serious | yes | yes | No ARIA attribute is used that the role forbids | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 5c01ea |
| 16 | `aria-required-attr` | critical | yes | yes | Roles have every ARIA attribute they require | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 4e8ab6 |
| 17 | `aria-required-children` | critical | yes | yes | Roles that need specific owned roles have them | cat.aria wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.1 | bc4a75 ff89c9 |
| 18 | `aria-required-parent` | critical | yes | yes | Roles that need a specific context role sit inside it | cat.aria wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.1 | ff89c9 |
| 19 | `aria-roledescription` | serious | no | yes | aria-roledescription is only used on elements with a suitable role (deprecated rule) | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 deprecated |  |
| 20 | `aria-roles` | critical | yes | yes | Every role attribute value is a valid, non-abstract role | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 674b10 |
| 21 | `aria-tab-name` | serious | yes | yes | Elements with role tab have an accessible name | cat.aria wcag2a wcag412 TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-7.1.1 |  |
| 22 | `aria-text` | serious | yes |  | Elements with role text have no focusable descendants | cat.aria best-practice |  |
| 23 | `aria-toggle-field-name` | serious | yes | yes | ARIA toggle controls (checkbox, switch, radio, menuitemcheckbox, …) have an accessible name | cat.aria wcag2a wcag412 TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-7.1.1 | e086e5 |
| 24 | `aria-tooltip-name` | serious | yes | yes | Elements with role tooltip have an accessible name | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 |  |
| 25 | `aria-treeitem-name` | serious | yes |  | Elements with role treeitem have an accessible name | cat.aria best-practice |  |
| 26 | `aria-valid-attr-value` | critical | yes | yes | ARIA attribute values are valid for their type | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 6a7281 |
| 27 | `aria-valid-attr` | critical | yes | yes | Attributes starting with aria- are defined ARIA attributes | cat.aria wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 5f99a7 |
| 28 | `audio-caption` | critical | no | yes | audio elements have a captions track (deprecated rule) | cat.time-and-media wcag2a wcag121 EN-301-549 EN-9.1.2.1 section508 section508.22.a deprecated | 2eb176 afb423 |
| 29 | `autocomplete-valid` | serious | yes | yes | autocomplete values are valid tokens appropriate to the field | cat.forms wcag21aa wcag135 EN-301-549 EN-9.1.3.5 ACT RGAAv4 RGAA-11.13.1 | 73f2c2 |
| 30 | `avoid-inline-spacing` | serious | yes | yes | Inline style does not lock text spacing with !important | cat.structure wcag21aa wcag1412 EN-301-549 EN-9.1.4.12 ACT | 24afc2 9e45ec 78fd32 |
| 31 | `blink` | serious | yes | yes | The blink element is not used | cat.time-and-media wcag2a wcag222 section508 section508.22.j TTv5 TT2.b EN-301-549 EN-9.2.2.2 RGAAv4 RGAA-13.8.1 |  |
| 32 | `button-name` | critical | yes | yes | Buttons have discernible text | cat.name-role-value wcag2a wcag412 section508 section508.22.a TTv5 TT6.a EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.9.1 | 97a4e1 m6b1q3 |
| 33 | `bypass` | serious | yes | yes | The page offers a way to skip repeated blocks (landmark, heading or skip link) | cat.keyboard wcag2a wcag241 section508 section508.22.o TTv5 TT9.a EN-301-549 EN-9.2.4.1 RGAAv4 RGAA-12.7.1 | cf77f2 047fe0 b40fd1 3e12e1 ye5d6e |
| 34 | `color-contrast-enhanced` | serious | no |  | Text meets the WCAG AAA (enhanced) contrast thresholds | cat.color wcag2aaa wcag146 ACT | 09o5cg |
| 35 | `color-contrast` | serious | yes | yes | Text meets the WCAG AA contrast thresholds against its background | cat.color wcag2aa wcag143 TTv5 TT13.c EN-301-549 EN-9.1.4.3 ACT RGAAv4 RGAA-3.2.1 | afw4f7 09o5cg |
| 36 | `css-orientation-lock` | serious | no | yes | Style sheets do not lock content to one display orientation | cat.structure wcag134 wcag21aa EN-301-549 EN-9.1.3.4 RGAAv4 RGAA-13.9.1 experimental | b33eff |
| 37 | `definition-list` | serious | yes | yes | dl elements contain only properly ordered dt/dd groups and allowed elements | cat.structure wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.3 |  |
| 38 | `dlitem` | serious | yes | yes | dt and dd elements are contained in a dl | cat.structure wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.3 |  |
| 39 | `document-title` | serious | yes | yes | The document has a non-empty title element | cat.text-alternatives wcag2a wcag242 TTv5 TT12.a EN-301-549 EN-9.2.4.2 ACT RGAAv4 RGAA-8.5.1 | 2779a5 |
| 40 | `duplicate-id-active` | serious | no |  | Focusable elements do not share an id (deprecated rule) | cat.parsing wcag2a-obsolete wcag411 deprecated | 3ea0c8 |
| 41 | `duplicate-id-aria` | critical | yes | yes | ids referenced by ARIA or labels are unique | cat.parsing wcag2a wcag412 EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-8.2.1 | 3ea0c8 |
| 42 | `duplicate-id` | minor | no |  | id attribute values are unique (deprecated rule) | cat.parsing wcag2a-obsolete wcag411 deprecated | 3ea0c8 |
| 43 | `empty-heading` | minor | yes |  | Headings have discernible text | cat.name-role-value best-practice | ffd0e9 |
| 44 | `empty-table-header` | minor | yes |  | Table header cells have discernible text | cat.name-role-value best-practice |  |
| 45 | `focus-order-semantics` | minor | no |  | Elements in the focus order have an appropriate interactive role | cat.keyboard best-practice RGAAv4 RGAA-12.8.1 experimental |  |
| 46 | `form-field-multiple-labels` | moderate | yes | yes | A form field does not have more than one label element | cat.forms wcag2a wcag332 TTv5 TT5.c EN-301-549 EN-9.3.3.2 RGAAv4 RGAA-11.2.1 |  |
| 47 | `frame-focusable-content` | serious | yes | yes | Frames with focusable content are not removed from the tab order | cat.keyboard wcag2a wcag211 TTv5 TT4.a EN-301-549 EN-9.2.1.1 RGAAv4 RGAA-7.3.2 | akn7bn |
| 48 | `frame-tested` | critical | yes |  | Every frame was tested with the engine loaded | cat.structure best-practice review-item |  |
| 49 | `frame-title-unique` | serious | yes | yes | Frames have unique title text | cat.text-alternatives wcag2a wcag412 TTv5 TT12.d EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-2.2.1 | 4b1c6c |
| 50 | `frame-title` | serious | yes | yes | Frames have an accessible name | cat.text-alternatives wcag2a wcag412 section508 section508.22.i TTv5 TT12.d EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-2.1.1 | cae760 |
| 51 | `heading-order` | moderate | yes |  | Heading levels increase by at most one | cat.semantics best-practice |  |
| 52 | `hidden-content` | minor | no |  | Reports hidden content so it can be reviewed | cat.structure best-practice experimental review-item |  |
| 53 | `html-has-lang` | serious | yes | yes | The html element has a lang attribute | cat.language wcag2a wcag311 TTv5 TT11.a EN-301-549 EN-9.3.1.1 ACT RGAAv4 RGAA-8.3.1 | b5c3f8 |
| 54 | `html-lang-valid` | serious | yes | yes | The html lang attribute is a valid language tag | cat.language wcag2a wcag311 TTv5 TT11.a EN-301-549 EN-9.3.1.1 ACT RGAAv4 RGAA-8.4.1 | bf051a |
| 55 | `html-xml-lang-mismatch` | moderate | yes | yes | html lang and xml:lang agree on the base language | cat.language wcag2a wcag311 EN-301-549 EN-9.3.1.1 ACT RGAAv4 RGAA-8.3.1 | 5b7ae0 |
| 56 | `identical-links-same-purpose` | minor | no |  | Links with the same accessible name go to equivalent places | cat.semantics wcag2aaa wcag249 | b20e66 |
| 57 | `image-alt` | critical | yes | yes | img elements have a text alternative or are marked presentational | cat.text-alternatives wcag2a wcag111 section508 section508.22.a TTv5 TT7.a TT7.b EN-301-549 EN-9.1.1.1 ACT RGAAv4 RGAA-1.1.1 | 23a2a8 |
| 58 | `image-redundant-alt` | minor | yes |  | Image text alternatives do not repeat surrounding link or button text | cat.text-alternatives best-practice |  |
| 59 | `input-button-name` | critical | yes | yes | input buttons have discernible text | cat.name-role-value wcag2a wcag412 section508 section508.22.a TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.9.1 | 97a4e1 |
| 60 | `input-image-alt` | critical | yes | yes | Image inputs have a text alternative | cat.text-alternatives wcag2a wcag111 wcag412 section508 section508.22.a TTv5 TT7.a EN-301-549 EN-9.1.1.1 EN-9.4.1.2 ACT RGAAv4 RGAA-1.1.3 | 59796f |
| 61 | `label-content-name-mismatch` | serious | yes | yes | A widget named from its content includes its visible text in its name | cat.semantics wcag21a wcag253 EN-301-549 EN-9.2.5.3 RGAAv4 RGAA-6.1.5 | 2ee8b8 |
| 62 | `label-title-only` | serious | yes |  | Form fields are not labelled only by title or aria-describedby | cat.forms best-practice |  |
| 63 | `label` | critical | yes | yes | Form fields have a label | cat.forms wcag2a wcag412 section508 section508.22.n TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.1.1 | e086e5 |
| 64 | `landmark-banner-is-top-level` | moderate | yes |  | The banner landmark is not inside another landmark | cat.semantics best-practice |  |
| 65 | `landmark-complementary-is-top-level` | moderate | no |  | Complementary landmarks are top level (deprecated rule) | cat.semantics best-practice deprecated |  |
| 66 | `landmark-contentinfo-is-top-level` | moderate | yes |  | The contentinfo landmark is not inside another landmark | cat.semantics best-practice |  |
| 67 | `landmark-main-is-top-level` | moderate | yes |  | The main landmark is not inside another landmark | cat.semantics best-practice |  |
| 68 | `landmark-no-duplicate-banner` | moderate | yes |  | The page has at most one banner landmark | cat.semantics best-practice |  |
| 69 | `landmark-no-duplicate-contentinfo` | moderate | yes |  | The page has at most one contentinfo landmark | cat.semantics best-practice |  |
| 70 | `landmark-no-duplicate-main` | moderate | yes |  | The page has at most one main landmark | cat.semantics best-practice |  |
| 71 | `landmark-one-main` | moderate | yes |  | The page has a main landmark | cat.semantics best-practice |  |
| 72 | `landmark-unique` | moderate | yes |  | Landmarks of the same role have distinct names | cat.semantics best-practice |  |
| 73 | `link-in-text-block` | serious | yes | yes | Links in running text are distinguishable without relying on colour | cat.color wcag2a wcag141 TTv5 TT13.a EN-301-549 EN-9.1.4.1 RGAAv4 RGAA-10.6.1 |  |
| 74 | `link-name` | serious | yes | yes | Links have discernible text | cat.name-role-value wcag2a wcag244 wcag412 section508 section508.22.a TTv5 TT6.a EN-301-549 EN-9.2.4.4 EN-9.4.1.2 ACT RGAAv4 RGAA-6.2.1 | c487ae |
| 75 | `list` | serious | yes | yes | ul and ol contain only li, script or template children | cat.structure wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.1 |  |
| 76 | `listitem` | serious | yes | yes | li elements are contained in ul, ol or menu | cat.structure wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.3.1 |  |
| 77 | `marquee` | serious | yes | yes | The marquee element is not used | cat.parsing wcag2a wcag222 TTv5 TT2.b EN-301-549 EN-9.2.2.2 RGAAv4 RGAA-13.8.1 |  |
| 78 | `meta-refresh-no-exceptions` | minor | no |  | meta refresh is not used for delayed refresh or redirect at all | cat.time-and-media wcag2aaa wcag224 wcag325 | bisz58 |
| 79 | `meta-refresh` | critical | yes | yes | meta refresh does not refresh or redirect after a delay | cat.time-and-media wcag2a wcag221 TTv5 TT8.a EN-301-549 EN-9.2.2.1 RGAAv4 RGAA-13.1.2 | bc659a bisz58 |
| 80 | `meta-viewport-large` | minor | yes |  | The viewport meta allows substantial zoom | cat.sensory-and-visual-cues best-practice |  |
| 81 | `meta-viewport` | moderate | yes | yes | The viewport meta does not disable zoom or cap it below 200% | cat.sensory-and-visual-cues wcag2aa wcag144 EN-301-549 EN-9.1.4.4 ACT RGAAv4 RGAA-10.4.2 | b4f0c3 |
| 82 | `nested-interactive` | serious | yes | yes | Interactive controls do not contain focusable descendants | cat.keyboard wcag2a wcag412 TTv5 TT6.a EN-301-549 EN-9.4.1.2 RGAAv4 RGAA-7.1.1 | 307n5z |
| 83 | `no-autoplay-audio` | moderate | yes | yes | Autoplaying media does not play audio longer than 3 s without a control | cat.time-and-media wcag2a wcag142 TTv5 TT2.a EN-301-549 EN-9.1.4.2 ACT RGAAv4 RGAA-4.10.1 | 80f0bf |
| 84 | `object-alt` | serious | yes | yes | object elements have a text alternative | cat.text-alternatives wcag2a wcag111 section508 section508.22.a EN-301-549 EN-9.1.1.1 RGAAv4 RGAA-1.1.6 | 8fc3b6 |
| 85 | `p-as-heading` | serious | no | yes | Bold or large paragraphs are not used in place of headings | cat.semantics wcag2a wcag131 EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-9.1.3 experimental |  |
| 86 | `page-has-heading-one` | moderate | yes |  | The page contains a level-one heading | cat.semantics best-practice |  |
| 87 | `presentation-role-conflict` | minor | yes |  | Elements marked presentational are not exposed anyway (no global ARIA, not focusable) | cat.aria best-practice ACT | 46ca7f |
| 88 | `region` | moderate | yes |  | All page content is inside a landmark | cat.keyboard best-practice RGAAv4 RGAA-9.2.1 |  |
| 89 | `role-img-alt` | serious | yes | yes | Elements with role img have a text alternative | cat.text-alternatives wcag2a wcag111 section508 section508.22.a TTv5 TT7.a EN-301-549 EN-9.1.1.1 ACT RGAAv4 RGAA-1.1.1 | 23a2a8 |
| 90 | `scope-attr-valid` | moderate | yes |  | The scope attribute is used correctly on table headers | cat.tables best-practice |  |
| 91 | `scrollable-region-focusable` | serious | yes | yes | Scrollable regions are keyboard reachable | cat.keyboard wcag2a wcag211 wcag213 TTv5 TT4.a EN-301-549 EN-9.2.1.1 EN-9.2.1.3 RGAAv4 RGAA-7.3.2 | 0ssw9k |
| 92 | `select-name` | critical | yes | yes | select elements have an accessible name | cat.forms wcag2a wcag412 section508 section508.22.n TTv5 TT5.c EN-301-549 EN-9.4.1.2 ACT RGAAv4 RGAA-11.1.1 | e086e5 |
| 93 | `server-side-image-map` | minor | yes | yes | Server-side image maps are not used | cat.text-alternatives wcag2a wcag211 section508 section508.22.f TTv5 TT4.a EN-301-549 EN-9.2.1.1 RGAAv4 RGAA-1.1.4 |  |
| 94 | `skip-link` | moderate | yes |  | Skip links point at a focusable target that exists | cat.keyboard best-practice RGAAv4 RGAA-12.7.1 |  |
| 95 | `summary-name` | serious | yes | yes | summary elements have discernible text | cat.name-role-value wcag2a wcag412 section508 section508.22.a TTv5 TT6.a EN-301-549 EN-9.4.1.2 |  |
| 96 | `svg-img-alt` | serious | yes | yes | svg elements with an image role have a text alternative | cat.text-alternatives wcag2a wcag111 section508 section508.22.a TTv5 TT7.a EN-301-549 EN-9.1.1.1 ACT RGAAv4 RGAA-1.1.5 | 7d6734 |
| 97 | `tabindex` | serious | yes |  | No element has a tabindex greater than zero | cat.keyboard best-practice |  |
| 98 | `table-duplicate-name` | minor | yes |  | A table caption and summary are not identical | cat.tables best-practice RGAAv4 RGAA-5.2.1 |  |
| 99 | `table-fake-caption` | serious | no | yes | Data tables use caption rather than a spanning cell as a caption | cat.tables experimental wcag2a wcag131 section508 section508.22.g EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-5.4.1 |  |
| 100 | `target-size` | serious | no | yes | Touch targets are large enough or adequately spaced | cat.sensory-and-visual-cues wcag22aa wcag258 EN-301-549v4 EN-9.2.5.8 |  |
| 101 | `td-has-header` | critical | no | yes | Data cells in large tables have headers | cat.tables experimental wcag2a wcag131 section508 section508.22.g TTv5 TT14.b EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-5.7.4 |  |
| 102 | `td-headers-attr` | serious | yes | yes | headers attributes only reference cells in the same table | cat.tables wcag2a wcag131 section508 section508.22.g TTv5 TT14.b EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-5.7.4 | a25f45 |
| 103 | `th-has-data-cells` | serious | yes | yes | Table headers refer to data cells | cat.tables wcag2a wcag131 section508 section508.22.g TTv5 TT14.b EN-301-549 EN-9.1.3.1 RGAAv4 RGAA-5.7.1 | d0f69e |
| 104 | `valid-lang` | serious | yes | yes | lang attributes on elements are valid language tags | cat.language wcag2aa wcag312 TTv5 TT11.b EN-301-549 EN-9.3.1.2 ACT RGAAv4 RGAA-8.8.1 | de46e4 |
| 105 | `video-caption` | critical | yes | yes | video elements have captions | cat.text-alternatives wcag2a wcag122 section508 section508.22.a TTv5 TT17.a EN-301-549 EN-9.1.2.2 RGAAv4 RGAA-4.3.1 | eac66b |

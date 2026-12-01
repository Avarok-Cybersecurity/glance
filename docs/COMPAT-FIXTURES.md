# Reference integration fixtures still failing (axe-core 4.14.1)

## Reference fixtures that depend on the reference's own test harness

Fixtures from the reference's integration suite (conformance/fixtures/) that the reference itself
fails under our runner. Nothing public explains them (gap G1, docs/spec/integration-fixtures.md
§6). Ruled out for all ten: loading the engine in the head or after load, viewport 800x600 or
1280x900, a 1.5 s wait, fragment by `innerHTML` or parsed, Chromium 131/140/159, the whole
document as context; no page error and no missing script in any of them. Every one is
consistent with the reference running without access to custom elements' internals that its own
harness would provide, but that is not shown.

| Rule | Fixture | Status | Reference under our runner; also ruled out |
|---|---|---|---|
| `aria-allowed-attr` | `failures` | inherent: depends on the reference's own test harness | `#fail11` not a violation; matches a custom element whose internals role is hidden (then `incomplete`) |
| `aria-allowed-attr` | `passes` | inherent: depends on the reference's own test harness | `#pass105` not a pass; same mechanism |
| `aria-required-attr` | `required-attr` | inherent: depends on the reference's own test harness | `#pass15` a violation; matches a required state set only on hidden internals |
| `aria-required-children` | `aria-required-children` | inherent: depends on the reference's own test harness | `#pass20` a violation, `#pass21` incomplete; matches owned children whose internals roles are hidden |
| `aria-required-parent` | `aria-required-parent` | inherent: depends on the reference's own test harness | `#pass15` a violation; matches a parent whose internals role is hidden |
| `aria-valid-attr-value` | `aria-valid-attr-value` | inherent: depends on the reference's own test harness | `#internals-pass` a violation; matches internals properties that are hidden |
| `list` | `list` | inherent: depends on the reference's own test harness | `#internalul`, `#internalol` violations; matches list items whose internals roles are hidden |
| `listitem` | `listitem` | inherent: depends on the reference's own test harness | `#internal` a violation; matches a list parent whose internals role is hidden |
| `heading-order` | `heading-order` | inherent: depends on the reference's own test harness | `#heading9` a pass, not a violation; candidates: a hidden internals `ariaLevel`, or headings outside the fixture container (the rule reads them; our page has none) |
| `target-size` | `target-size` | inherent: depends on the reference's own test harness | `#incomplete7`, `#incomplete8` violations, not incomplete; candidates: a hidden internals widget role, or targets outside the container (the rule reads them; our page has none) |

## Reference fixtures glance still fails, not reproduced black-box

Fixtures the reference passes under our runner while glance does not, where every page we built
from the public rule pages and the CI log (fixture ids, groups, glance's per-check diagnostics)
agrees between the two engines. Each stays in conformance/fixtures/known.json with a reason that
names its row here. "Probed" lists what was tried in conformance/differential; none of it matched.

| Rule | Fixture node | Observed | Probed without a difference | Status |
|---|---|---|---|---|
| `aria-hidden-focus` | `#incomplete1`, `#incomplete2` | glance: violation, `focusable-not-tabbable` fails; reference: incomplete | `onfocus` handlers (now handled, case 44), open dialogs in every visibility state, about 60 focusable and tabindex variants, summary and area forms (case 45) | open |
| `aria-prohibited-attr` | `#fail25`, `#fail26`, `#fail29`, `#fail30` | glance: pass; reference: violation | `aria-label` on every HTML element and 20 roles, unknown, SVG and MathML elements (cases 90-92), presentational table and list contexts, hidden label targets (case 93) | open |
| `autocomplete-valid` | `#pass91`, `#pass92` | glance: violation; reference: pass | about 300 token, section, `webauthn`, input-type, case, white-space, readonly, disabled and hidden combinations | open |
| `button-name` | `button[role="gridcell"]:nth-child(25)` | glance: violation; reference: not applicable | buttons with 23 role overrides inside and outside grids, about 20 hiding techniques | open |
| `image-alt` | `#violation12` | glance: not applicable; reference: violation | presentational, focusable and white-space `alt` forms (case 70) | open |
| `input-button-name`, `input-image-alt` | `#inapplicable1` | glance: violation; reference: not applicable | role overrides, about 50 hiding and context variants, SVG and MathML namespaced inputs (the reference reports those; glance does not) | open |
| `label`, `select-name` | `label` `#fail11`, `#fail13`; `select-name` `#fail9` | glance: pass through `aria-labelledby`; reference: violation | about 70 `aria-labelledby` target forms: hidden in every way, empty, white space and format characters, raw-text elements and self references (now handled, case 71), hidden inputs (now handled, case 72), embedded controls, images, SVG and MathML, `title`-only and `aria-label`-only targets | open |
| `label-content-name-mismatch` | `#incomplete2`, `#incomplete15`, `#incomplete16`, `#pass15`, `#pass17` | ligature-icon text: the reference decides from rendered glyphs | glance does no glyph rendering; probes show plain text such as `abc` and `a b c` judged by pixel comparison | inherent until glance measures glyphs |
| `object-alt` | `#violation9` | glance: not applicable (it sees a fallback box); reference: violation | aborted, 404, `data:`, `about:` and loaded png, wav, pdf, mp4, svg, html and text resources with text, `div`, `span`, `br` and nested-object fallback; no 404 is logged for this fixture in CI | open; the fallback-box rule it follows is black-box confirmed (cases 18-20) and fixed `#inapplicable3`, so it is kept |
| `td-headers-attr` | `#pass4` | glance: violation; reference: pass | ids duplicated across and outside tables (now handled, case 22), spans, header roles, white space in `headers` | open |
| `th-has-data-cells` | `#pass4` | glance: incomplete; reference: pass | header-to-header description observed in part (docs/spec/rules-structure-media-frames-tables.md, open question) | open |

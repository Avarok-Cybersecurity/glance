# Known differences on the recorded pages

Per-node differences between glance and the reference that remain on the recorded real pages
(`conformance/real-pages/run.mjs`, each engine on a fresh load of the phase-0 HARs). Each is
listed in conformance/real-pages/known.json by page, rule, kind and node count; the run fails
when a kind is not listed, its count changes, or a listed kind stops occurring. The rule table
in [COMPAT.md](COMPAT.md) counts these nodes per rule.

## target-size

| Row | Where | Reference | glance |
|---|---|---|---|
| non-target covers | mdn-elements, the `placement-note` target and its neighbours (7 nodes) | elements painted over a target that are not targets (a sibling, an ancestor's wrapper, a transparent box) still split its free pieces for the offset check | only targets split them, so offsets and the checks listed differ; size is unaffected |
| `large` | wiki-ww2, 5 large targets (358×277 and similar) | a passing check reports `{"messageKey":"large","minSize":24}` (size) or `{"messageKey":"large","minOffset":24}` (offset); seen for a 240px square and up, not for 220px, 30×600 or 1276×50 | reports the measured width and height or offset |
| related-node order | wiki-ww2, 1 violation | lists the neighbours in its own order | lists them in document order |

## link-in-text-block

docs/spec/rules-visual-link-in-text-block.md, §Applicability and §Checks 5.

| Row | Where | Reference | glance |
|---|---|---|---|
| `bgOverlap` | wiki-ww2: 406 links in the references and first paragraphs, plus 51 reported `elmPartiallyObscuring` and 1 `bgImage` | incomplete. Scrolled into view each link is topmost, so the reference probably scrolls it under the page's sticky header | passes: glance does not scroll the page, since that changes the user's page |
| colour check undecided, style passes | wiki-ww2 (506 links), whatwg-parsing (3) | passes, listing only `link-in-text-block-style` | passes, listing `link-in-text-block` and `link-in-text-block-style` |
| inline-block link | none on the recorded pages | a link alone in an inline-block inside a paragraph of text is tested (bgOverlap) | takes the inline-block as the block and finds the link not applicable |

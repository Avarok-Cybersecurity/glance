# REFRESH — npm:axe-core

Project name **glance** (npm `@avarok/glance`, Rust crate `glance-a11y`, repo Avarok-Cybersecurity/glance, site glance.avarok.net).

## Target facts
- Package: axe-core 4.14.1 (`npm view axe-core version license` → 4.14.1, MPL-2.0), 2026-11-29.
- Reach: about 484M downloads/month; @axe-core/playwright about 106M/month (vetting scan).
- Speed claim: none in its pitch. Its API docs have a section on performance for large pages.
- Owner approved starting this refresh on 2026-11-29.

## Licence verdict
MPL-2.0 (file copyleft) → **full clean room** (references/clean-room.md §1).
- Implementer: this agent (software-refresher). It never opens axe-core's implementation, rule,
  check or locale source. Phase 0 only injected `require('axe-core').source` into a page and
  observed outputs and its own `performanceTimer` console lines (black box).
- Spec agents: three separate Opus agents (A: API, options, results, concepts; B: ARIA, name and
  form rules; C: visual, structure and media rules), spawned 2026-11-29 after the phase 0 gate,
  briefed with clean-room.md §2. The implementer has not read their working notes, only docs/spec/.

## Gates
| Phase | Gate | State | Evidence |
|---|---|---|---|
| 0 | profiling: rule evaluation dominates unavoidable DOM/layout access | **GO** | bench/phase0/results/phase0.jsonl |
| 1 | licence verdict recorded; spec committed before implementation | green | docs/spec/, this file |
| 2 | name free; contrast script passes | green | Phase 2 sections below |
| 3 | every public function maps to a COMPAT row | green | docs/COMPAT.md, docs/DESIGN.md, docs/design/01-08 |
| 4 | reference-derived suites pass; CI green on first run of final commit | green | main fd8b5fd: differential, ACT, reference fixtures, fast-mode subset all green (#45 merged 464a852) |
| 5 | headline ≥ 2× the reference, raw JSONL committed | green | bench/results/whole-2026-12-01.jsonl: wiki-ww2 3.03×, whatwg 2.64×, stress 2.51×, mdn 2.29×, app-small 1.42× (stated in README) |
| 6 | repo checklist complete | green | 2026-12-22 audit below |
| 7 | site dry run green; site live | green | glance.avarok.net 200 (/, llms.txt, sitemap.xml, index.md); #26 |
| 8 | release.yml: OIDC, `v*`-only environment, tag ↔ version check | green | .github/workflows/release.yml; environment `npm` tag policy `v*` |
| 9 | career.json entry | see 2026-12-22 audit | |
| 10 | launch | public repo, v0.1.0 on npm (2026-12-02) | 0.1.1 via the workflow: 2026-12-22 audit |

## Phase 0 — black-box profile (2026-11-29)
Machine: this Mac (darwin, Node 22.23.2), Playwright 1.65.1, Chrome Headless Shell 159.0.8154.6,
viewport 1280×900. Pages recorded once to HAR and replayed with network blocked
(`notFound: 'abort'`). Median of 5 after one warmup. Scripts: bench/phase0/*.mjs.

| Page | Elements | axe.run Citadel tags | axe.run all | 1 trivial rule | CDP DOMSnapshot (27 styles, rects, paint order) | in-page walk (27 styles + rect per element) | text rects |
|---|---|---|---|---|---|---|---|
| MDN HTML elements | 2,481 | 262 ms | 253 ms | 16 ms | 30 ms | 34 ms | 2 ms |
| Wikipedia WWII | 16,918 | 1,935 ms | 1,790 ms | 128 ms | 248 ms | 174 ms | 13 ms |
| WHATWG parsing | 15,024 | 1,514 ms | 1,608 ms | 81 ms | 269 ms | 82 ms | 14 ms |
| synthetic small app | 293 | 34 ms (+24 ms to inject source) | — | — | — | — | — |

performanceTimer breakdown (Citadel tags, one run each):
- MDN: audit 266 ms; rules 256 ms (gather 19, matches 83, checks 151); outside rules 9 ms.
  color-contrast 149 ms (56%), target-size 28 (10%), label-content-name-mismatch 19 (7%).
- Wikipedia: audit 1,708 ms; rules 1,698 (gather 129, matches 532, checks 1,032).
  color-contrast 850 (50%), target-size 215 (13%), link-in-text-block 194 (11%).
- WHATWG: audit 1,236 ms; rules 1,228 (gather 75, matches 360, checks 790).
  color-contrast 806 (65%), link-in-text-block 106 (9%), target-size 86 (7%).

Verdict: the unavoidable read of DOM, styles and layout is 30–270 ms (snapshot) or 34–174 ms
(in-page walk) against 262–1,935 ms for axe.run: rule evaluation is 7–11× the floor, and three
geometry rules (color-contrast, target-size, link-in-text-block) are 70–80% of it. 2× is
credible on large and medium pages. Small pages are the open risk: 34 ms run + 24 ms source
injection, so a wasm build must instantiate and run in under ~17 ms to claim 2× there.

## Phase 2 — name (2026-11-29)
| Candidate | GitHub org repo | <n>.avarok.net | @avarok/<n> | unscoped npm | crates.io |
|---|---|---|---|---|---|
| sightline, pharos, scry, lucent, keen, lumen, vantage | free | empty | free | taken | taken |
| **glance** | free | empty | free | taken | `glance` taken, `glance-a11y` free |
Chosen: glance (speed and sight in one word). Rejected pharos: a lighthouse, too near Lighthouse,
which embeds the target. Web search found no accessibility tool named glance; OpenStack Glance
is an unrelated image service. "axe"-like names avoided (trademark, clean-room.md §3).

## Phase 2 — brand (2026-11-29)
Mark: an eye-shaped lens of two circular arcs (violet), a pupil (violet) and a 270° sweep arc
around it (amber) for the single pass. No text; not an axe, hatchet or lighthouse. Geometry and
colours are generated by scripts/brand-mark.mjs from assets/palette.json; viewed at 16, 64 and
256 px on white and on the dark bg (eye and iris readable at 16 px). og-image generated by
scripts/brand-og.mjs, rendered with `rsvg-convert -w 1200 -h 630`, checked for overlap and
clipping. No speed-up number is stated anywhere (benchmarks not done).

Palette (assets/palette.json is the single source; the site config copies from it). Accents:
violet + amber, distinct from vortex (blue/green) and heic-rs (emerald).
| Token | Light | Dark |
|---|---|---|
| --bg | #ffffff | #120f17 |
| --fg | #1c1917 | #ede9f3 |
| --muted | #57534e | #b3abc0 |
| --line | #e7e5e4 | #2a2433 |
| --panel | #faf9f7 | #1a1622 |
| --link | #5b21b6 | #c4b5fd |
| --accent | #b45309 | #fbbf24 |
| --g1 | #6d28d9 | #c4b5fd |
| --g2 | #b45309 | #fbbf24 |
| --code | #f4f2ef | #221c2b |
| theme-color | #ffffff | #120f17 |
| mark lens / sweep | #6d28d9 / #b45309 (mark.svg) | #c4b5fd / #fbbf24 (mark-ondark.svg) |

`node scripts/brand-contrast.mjs` (exit 0):
```
PASS  light  fg #1c1917            on bg #ffffff       17.49:1  (min 7:1, body text)
PASS  light  fg #1c1917            on panel #faf9f7    16.62:1  (min 7:1, body text on panels and table heads)
PASS  light  fg #1c1917            on code #f4f2ef     15.65:1  (min 7:1, code text)
PASS  light  link #5b21b6          on bg #ffffff        8.98:1  (min 4.5:1, links)
PASS  light  link #5b21b6          on panel #faf9f7     8.54:1  (min 4.5:1, links on panels)
PASS  light  muted #57534e         on bg #ffffff        7.63:1  (min 4.5:1, muted text)
PASS  light  muted #57534e         on panel #faf9f7     7.25:1  (min 4.5:1, muted text on panels)
PASS  light  accent #b45309        on bg #ffffff        5.02:1  (min 3:1, accent (focus ring, note bar))
PASS  light  g1 #6d28d9            on bg #ffffff        7.10:1  (min 3:1, gradient stop 1)
PASS  light  g2 #b45309            on bg #ffffff        5.02:1  (min 3:1, gradient stop 2)
PASS  light  mark.lens #6d28d9     on bg #ffffff        7.10:1  (min 3:1, mark lens and pupil)
PASS  light  mark.sweep #b45309    on bg #ffffff        5.02:1  (min 3:1, mark sweep)
PASS  dark   fg #ede9f3            on bg #120f17       15.86:1  (min 7:1, body text)
PASS  dark   fg #ede9f3            on panel #1a1622    14.85:1  (min 7:1, body text on panels and table heads)
PASS  dark   fg #ede9f3            on code #221c2b     13.83:1  (min 7:1, code text)
PASS  dark   link #c4b5fd          on bg #120f17       10.28:1  (min 4.5:1, links)
PASS  dark   link #c4b5fd          on panel #1a1622     9.63:1  (min 4.5:1, links on panels)
PASS  dark   muted #b3abc0         on bg #120f17        8.59:1  (min 4.5:1, muted text)
PASS  dark   muted #b3abc0         on panel #1a1622     8.04:1  (min 4.5:1, muted text on panels)
PASS  dark   accent #fbbf24        on bg #120f17       11.37:1  (min 3:1, accent (focus ring, note bar))
PASS  dark   g1 #c4b5fd            on bg #120f17       10.28:1  (min 3:1, gradient stop 1)
PASS  dark   g2 #fbbf24            on bg #120f17       11.37:1  (min 3:1, gradient stop 2)
PASS  dark   mark.lens #c4b5fd     on bg #120f17       10.28:1  (min 3:1, mark lens and pupil)
PASS  dark   mark.sweep #fbbf24    on bg #120f17       11.37:1  (min 3:1, mark sweep)

all pairs meet their minimum
```
Negative control: set light `link` to #a78bfa in assets/palette.json → two FAIL lines
(links 2.72:1 on bg, 2.59:1 on panel), "2 pair(s) below minimum", exit 1. Restored; shasum of
palette.json identical before and after; rerun exit 0.

Files: assets/mark.svg, assets/mark-ondark.svg, assets/palette.json, assets/og-image.svg,
assets/og-image.png, scripts/brand-mark.mjs, scripts/brand-og.mjs, scripts/brand-contrast.mjs.
Regenerate: `node scripts/brand-mark.mjs && node scripts/brand-og.mjs && rsvg-convert -w 1200
-h 630 assets/og-image.svg -o assets/og-image.png && node scripts/brand-contrast.mjs`.
Launch list: upload assets/og-image.png as the GitHub social preview (no API).

## Phase 4 — proof (2026-11-29)
ACT runner (04-proof 4.1): conformance/act/, act-rules.github.io at `50d2bede1ee7`, fetched at
job time. After merging #12 (2026-11-29): 588 cases of the ACT rules that map to implemented
rules; results objects agree 577/588 (11 known, conformance/act/known.json), outcomes 578/588;
the reference matches the ACT expectation on 451/588 (consistent 574/588), departures listed
in docs/COMPAT-ACT.md. Before the merge: 307 cases, 306/307 agree. Finding: all 16
frame-focusable-content differential cases are inapplicable under both engines, so the
differential never exercised that rule; the ACT cases do, and glance misses them. Property
tests: crates/glance-a11y/tests/properties_{css,tree}.rs. Fuzzing: fuzz/ (nightly, own crate).
Incident: the first download lived in the repo (conformance/act/.cache/) and vitest's
`conformance/**/*.test.mjs` glob imported two of the ACT repository's own script tests (pure
string tests, no I/O). Fixed: the download must be in ACT_CACHE_DIR outside the repository
(the runner refuses otherwise) and vitest includes only conformance/act/*.test.mjs.

Negative controls (break, watch it fail, restore with a fresh mtime, `cmp` against the copy):
- ACT runner: a COMPAT-ACT.md departure row edited → "act section ... is stale", exit 1; a
  known.json key renamed → the real case reported as a new DIFF plus "did not run", exit 1;
  aria-required-children de-duplication removed and wasm rebuilt → 3 bc4a75 DIFFs, exit 1.
- Properties: contrast without lighter-over-darker → symmetry and 21:1 tests fail; `to_css`
  alpha printed `{:.3}` → round-trip fails; source-over dropping the backdrop alpha → both
  compositing properties fail; `aria-label` read as the first of aria-label/title in attribute
  order → the reordering property fails (a first control, first of aria-label/aria-labelledby,
  did NOT fail: labelledby takes precedence, so that break was order-blind; replaced);
  ancestors' aria-hidden ignored, and the excluded-ancestor walk disabled → the monotone
  property fails for each.
- Fuzz: the decoder's value-string check removed → snapshot_decode panics (strings.rs index
  out of range) within 120 s; `Rgba::new` clamping alpha to 2 → css_color finds
  `lch(0 0% 0 4)` and fails its range assertion. Real runs, 240 s each, no crash: 7.0 M
  (decoder) and 15.5 M (colour) executions.

## Clean-room log
- 2026-11-29, spec agent C: while listing tags it read the runtime object `window.axe._audit`
  in a page (introspection, not source files) to see which rules are enabled. It reports
  nothing from that went into docs/spec/; enabled/disabled facts were re-derived from a default
  `axe.run`. Recorded for completeness; implementer has not seen that output.
- 2026-11-29, spec agent A: `String(axe.getReporter('nope'))` printed a fragment of a
  built-in reporter function, and error stacks showed internal function names. It reports it
  used neither and stopped stringifying functions. Not in docs/spec/; implementer has not seen it.
- 2026-11-29: docs/spec/ (A, B, C: 48 files, about 5,950 lines) committed before any
  implementation file exists (git history shows the order).

## Phase 7 — browser measurement for the live demo (2026-11-30)
`node bench/browser/run.mjs` (bench/browser/results/chromium.jsonl): the demo's own harness
(demo/harness.mjs) under the site's CSP, Chromium 159.0.8154.6 (Playwright 1.65.1), Apple M3 Max,
Node 22.23.2, machine load 7-10 (other agents running). 9 iterations, a new browser context each
(real fetch every cold load), each engine in its own fresh iframe, random order, same 64 rules
(rules.json `implemented`); warm = 7 rounds per iteration (63 runs). Medians, ms:

| Page | Elements | Phase | axe-core 4.14.1 | glance 0.1.0 |
|---|---|---|---|---|
| small app page | 295 | download + start-up | 35.9 | 5.6 |
| | | first run | 29.2 | 24.5 |
| | | warm run | 20.6 | 6.1 |
| docs/*.md, docs/design, docs/spec rendered | 20,560 | download + start-up | 181.6 | 110.0 |
| | | first run | 441.3 | 233.4 |
| | | warm run | 397.5 | 204.4 |

Equivalence: same violation and incomplete rule ids and failing targets on both pages, every
iteration (passes are not part of the check; counts were equal here: 0 · 19 · 1 and 0 · 22 · 1).
Decision: glance is faster warm and cold on both pages → the demo
ships (demo/addon.mjs). Phase 5 replaces these with the full benchmark.

## Audit and close-out (2026-12-22)
State found:
- main = v0.1.0 tag = fd8b5fd. 0.1.0 was published to npm by hand on 2026-12-02 (the release
  run 46798946324 found it on npm and skipped); its four dist files are byte-identical to a
  build of fd8b5fd. No provenance on 0.1.0.
- #45 fixture fixes: merged (464a852). speed-move (#54) and speed-4 fast trades (#55): merged.
- Benchmarks: README, bench/results/whole.md and the charts come from
  whole-2026-12-01.jsonl, measured at 1b553a2. `git diff 1b553a2 fd8b5fd -- crates js
  rules.json` is empty, so they are main's numbers; no re-run needed.
- Stale: README status ("not released yet"), the README's three `<!-- RULES -->`
  placeholders (an unfilled template marker, rendered empty on GitHub, npm and the site),
  COMPAT.md's rules prose ("All 70 are planned", ACT "still to be wired"), llms.txt,
  CHANGELOG (no release section), the ledger row. No career.json entry.
- Open issue #50 (aria-command-name on svg/math role=button) is a documented difference.

Speed: stopping rule. The headline gate holds (≥2× on the four large and medium pages). On
floor-2026-12-01.jsonl the unavoidable page read is 13–34% of glance's exact run (mdn 27.5 of
122.9 ms, wiki 197.9 of 578.8, whatwg 153.2 of 562.8, stress 136.4 of 569, app-small 4.9 of
38.8), so rule evaluation still has headroom in principle, but the last structural A/Bs
(speed-3 follow-ups, allocator swap to talc) each moved the run by less than 3% or not at all
(ledger, 2026-12-01). Further exact-mode work needs a new mechanism, not tuning; it is out of
scope for the 0.1 line. Small pages stay at 1.4× and the README says so.

Dependabot: #65 (npm dev deps) merged green through scripts/merge/merge-pr.sh. #27
(wasm-bindgen 0.2.130) is red: the wasm build and the site dry run fail, because the CLI is
pinned at 0.2.129 in CI and release.yml; it needs the pin moved with it. #30 (actions) is
green but moves release.yml's pinned setup-node from v7.1.0 back to v6.5.0, so not merged.

Release: v0.1.1 (GitHub release at 372a7ca) ran release.yml run 51094384262, which was
cancelled at its 45-minute limit inside the serial differential re-run (43 min in); nothing was
published. Fix without raising the limit: release.yml now requires CI's run on the tagged commit
to have succeeded (the same suites in parallel jobs) and no longer re-runs the differential
suite. Shipped as 0.1.2.

Release v0.1.2 (1a2f090, CI run 51119261124 green first): release run 51132737309 built,
tested, signed provenance (sigstore log index 4549284245), then `npm publish` got E404: npm has
no trusted publisher configured for @avarok/glance (0.1.0 was published by hand). Owner step:
`npx -y npm@11.21.2 trust github @avarok/glance --file release.yml --repo
Avarok-Cybersecurity/glance --env npm --allow-publish -y`, then re-run run 51132737309 (or cut
0.1.3).

Portfolio: career.json entry merged (tbraun96/tbraun96#13), stats pinned to fd8b5fd.

Try now (owner addition, 2026-12-22): #67 (Browser Run render, SSRF guards, crawl, score,
budget Durable Object, live comparison of any page) and #69 (snapshots in a Durable Object;
the Cache API store answered 410 on live). Deploy of #67: green. Deploy of #69 (run
51167222902): the Worker went live and works (live scans of example.com at 1280 and 390 px:
render, frame and thumbnail 200; live refusals for 169.254.169.254, 127.0.0.1, [::1],
2130706433), but the production Lighthouse gate scored /docs/design/01-interface/ performance
99 (FCP/LCP), and the automatic rollback was refused by Cloudflare because the previous version
predates Durable Object migration try-now-v2. Not re-run; the next push to main deploys again.
Rollbacks across a DO migration are impossible by design: a broken Try now release must be
fixed forward.

## Open
- npm trusted publishing (owner command above); then 0.1.2 reaches npm.
- Turnstile keys (crawl stays off until set): repo variable TURNSTILE_SITE_KEY, secret
  TURNSTILE_SECRET_KEY.
- #27 and #30 above.
- Issue #50.

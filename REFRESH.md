# REFRESH — npm:axe-core

Provisional directory name `_refresh-axe-core`; renamed once phase 2 picks the name.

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
- Spec agent: a separate Opus agent, spawned after the phase 0 gate (not yet).

## Gates
| Phase | Gate | State | Evidence |
|---|---|---|---|
| 0 | profiling: rule evaluation dominates unavoidable DOM/layout access | **GO** | bench/phase0/results/phase0.jsonl |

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

## Open
- Phase 1: spec agent, docs/spec/, SOURCES.md.

# glance: design

glance is an accessibility-rule engine whose rules run in Rust compiled to
`wasm32-unknown-unknown`, over a snapshot of the page read in one pass. Its public interface
follows axe-core **4.14.1**; docs/COMPAT.md lists what is implemented and every difference. It is written clean-room: the
specification in [spec/](spec/00-index.md) was produced from public documentation, W3C
standards and black-box behaviour, and the implementation was written from that
specification.

Behaviour differences: [COMPAT.md](COMPAT.md).

## Chapters

1. [The interface glance matches](design/01-interface.md)
2. [Architecture](design/02-architecture.md): collector, core, API layer, builds.
3. [Where the speed comes from](design/03-speed.md): mechanism, predicted numbers, risks.
4. [Proof plan](design/04-proof.md): ACT test cases, the differential suite, the
   reference's fixtures run from CI, Rust tests, negative controls.
5. [Phased plan](design/05-plan.md)
6. [Where the reference spends its time](design/06-reference-profile.md): the black-box
   profile behind the decision to start.
7. [Benchmark method](design/07-bench.md)
8. [Module contracts](design/08-core-contract.md): layout, snapshot, Host, facts, rules,
   results, rules.json.
9. [Live in-browser comparison](design/09-live-demo.md): the site's demo plan.

## Decisions in one place

- Reference: axe-core 4.14.1. MVP: the 70 rules tagged wcag2a, wcag2aa, wcag21a, wcag21aa or
  wcag22aa.
- One in-page walk builds the snapshot; everything else is read lazily through the Host
  trait and memoised, so no fact is fetched twice.
- The core is pure Rust (`no_std` + `alloc`); the browser is behind one trait.
- Colour contrast composes backgrounds from the snapshot and hit-tests only overlapping runs.
- rules.json is the single source for rule metadata and messages.
- Unimplemented rules are absent, never reported as passing.

## Fuzzing

`fuzz/` holds two cargo-fuzz targets. Each runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `css_color`: any text as a colour: in range, and the same colour again once written.
- `snapshot_decode`: any bytes as a recorded page: refused, or every node can be visited and every chain of parents ends.

Without a target: selectors, the rules themselves, and the JavaScript layer.

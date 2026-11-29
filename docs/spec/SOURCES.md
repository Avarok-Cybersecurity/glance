# Sources of the specification

docs/spec/ was written by three spec agents (A, B, C) from public documentation, published
standards and black-box runs of axe-core 4.14.1 (MPL-2.0), on 2026-11-29. None of them opened
the reference's implementation, rule, check or locale source. Their individual source lists:

- [SOURCES-A.md](SOURCES-A.md): API, options, results, concepts, rule metadata.
- [SOURCES-B.md](SOURCES-B.md): ARIA, name and form rules, and the ARIA data tables.
- [SOURCES-C.md](SOURCES-C.md): visual, geometry, structure and media rules.

Black-box inputs were HTML pages written by the spec agents. The recorder,
tools/blackbox/record.mjs, removes every human-readable string from the reference's output
before it is recorded.

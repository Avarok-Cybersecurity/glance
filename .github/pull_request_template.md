## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Checklist

- [ ] No axe-core source was opened, copied or paraphrased for this change (CONTRIBUTING.md, "The clean-room rule")
- [ ] `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `sh scripts/build-wasm.sh`, `node scripts/build-js.mjs`, `npm run typecheck` and `npm test` pass
- [ ] `npm run differential` passes; no differential case was edited to make glance pass
- [ ] `rules.json` edited instead of generated files; `npm run gen:check` passes
- [ ] Any new behaviour difference from axe-core 4.14.1 is listed in `docs/COMPAT.md`
- [ ] Every file we write is still 250 lines or fewer (`npm run check:lines`)
- [ ] No test-only code in `js/src` or `crates/*/src`
- [ ] Each fix has a negative control: the guarding test fails with the fix reverted
- [ ] Performance claims cite committed results under `bench/`, with machine, browser and Node.js version
- [ ] `CHANGELOG.md` updated under `[Unreleased]` if this changes observable behaviour

## Notes for the reviewer

<!-- Anything non-obvious: an observed reference behaviour being matched, a spec section, a bench page. -->

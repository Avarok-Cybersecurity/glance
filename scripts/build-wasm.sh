#!/bin/sh
# Builds the core to wasm32-unknown-unknown, generates the JS glue with wasm-bindgen (the CLI
# must match the crate's exact wasm-bindgen version) and shrinks it with wasm-opt when present.
# Output: js/wasm-pkg/ (glance_wasm.js, glance_wasm.d.ts, glance_wasm_bg.wasm), gitignored.
#   sh scripts/build-wasm.sh                  the shipped build
#   sh scripts/build-wasm.sh --names <dir>    the same code keeping function names, into <dir>,
#                                             for profiling (bench/whole/profile.mjs)
set -eu
cd "$(dirname "$0")/.."
OUT=js/wasm-pkg
KEEP=""
if [ "$#" -gt 0 ]; then
  if [ "$#" -ne 2 ] || [ "$1" != "--names" ]; then echo "usage: build-wasm.sh [--names <dir>]" >&2; exit 2; fi
  OUT=$2
  KEEP="-g"
fi
WANT=$(sed -n 's/^wasm-bindgen = "=\(.*\)"/\1/p' crates/glance-wasm/Cargo.toml)
HAVE=$(wasm-bindgen --version | awk '{print $2}')
if [ "$WANT" != "$HAVE" ]; then
  echo "build-wasm: wasm-bindgen CLI $HAVE does not match the crate's $WANT" >&2
  exit 1
fi
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} cargo build --release --target wasm32-unknown-unknown -p glance-wasm
rm -rf "$OUT"
wasm-bindgen --target web --out-dir "$OUT" --out-name glance_wasm ${KEEP:+--keep-debug} \
  target/wasm32-unknown-unknown/release/glance_wasm.wasm
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz $KEEP --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals --enable-reference-types --enable-multivalue \
    "$OUT/glance_wasm_bg.wasm" -o "$OUT/glance_wasm_bg.wasm"
else
  echo "build-wasm: wasm-opt not on PATH; skipping size optimisation" >&2
fi
ls -l "$OUT/glance_wasm_bg.wasm"

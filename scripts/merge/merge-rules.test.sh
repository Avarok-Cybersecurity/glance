#!/bin/bash
# Tests for merge-rules.sh. Usage: bash merge-rules.test.sh [rules-file]; exits 1 on any failure.
. "${1:-$(dirname "$0")/merge-rules.sh}"
fails=0
check() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$2', want '$3'"; fails=$((fails + 1)); fi; }
shared() { printf '%s\n' "$@" | touches_shared_files && echo yes || echo no; }

check "differential known.json"   "$(shared conformance/differential/known.json)" yes
check "fixtures known.json"       "$(shared conformance/fixtures/known.json)" yes
check "COMPAT.md"                 "$(shared docs/COMPAT.md)" yes
check "COMPAT-FAST.md"            "$(shared docs/COMPAT-FAST.md)" yes
check "COMPAT-ACT.md"             "$(shared docs/COMPAT-ACT.md)" yes
check "README"                    "$(shared README.md)" yes
check "options-run spec"          "$(shared docs/spec/options-run.md)" yes
check "generated rust"            "$(shared crates/glance-a11y/src/generated/rules_meta.rs)" yes
check "generated ts"              "$(shared js/src/generated/rules.ts)" yes
check "act-map"                   "$(shared conformance/act-map.json)" yes
check "mixed list, one shared"    "$(shared crates/x/src/a.rs docs/COMPAT.md)" yes
check "rule source only"          "$(shared crates/glance-a11y/src/rules/a.rs js/src/api/run.ts)" no
check "other spec"                "$(shared docs/spec/rules-aria.md)" no
check "a case file"               "$(shared conformance/cases/list/01.html)" no
check "known.json lookalike"      "$(shared conformance/known.json.bak)" no
check "nested README"             "$(shared crates/x/README.md)" no

check "shared, behind 0"   "$(merge_decision 1 0)" merge
check "shared, behind 3"   "$(merge_decision 1 3)" refuse-stale-base
check "unshared, behind 3" "$(merge_decision 0 3)" merge
check "unshared, behind 0" "$(merge_decision 0 0)" merge

[ "$fails" = 0 ] && echo "merge-rules: all passed" || { echo "merge-rules: $fails failed"; exit 1; }

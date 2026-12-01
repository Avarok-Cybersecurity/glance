#!/bin/bash
# Pure merge rules for merge-pr.sh. No I/O beyond stdin/stdout.
#
# Shared files: generated docs and code, known.json ratchets and COMPAT pages. Two PRs that each
# pass CI alone can break main together when both touch these (COMPAT.md went to 260 lines after
# #36 + #49), so such a PR merges only when its head already contains the current main.
SHARED_FILES_RE='(^|/)known\.json$|^docs/COMPAT|^README\.md$|^docs/spec/options-run\.md$|/generated/|^conformance/act-map\.json$'

# touches_shared_files: reads changed paths (one per line) on stdin; exit 0 if any is shared.
touches_shared_files() {
  grep -Eq "$SHARED_FILES_RE"
}

# merge_decision <touches_shared:0|1> <behind_by:int>: prints "merge" or "refuse-stale-base".
merge_decision() {
  local shared=$1 behind=$2
  if [ "$shared" = 1 ] && [ "$behind" != 0 ]; then echo refuse-stale-base; else echo merge; fi
}

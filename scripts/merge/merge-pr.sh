#!/bin/bash
# Usage: merge-pr.sh <pr> <min> — merges only when at least <min> check runs ON THE HEAD SHA have
# completed and every one of them succeeded/skipped/neutral. Reads check runs by SHA, never the PR
# rollup: right after a push the rollup can describe a different commit (merged #46 unchecked).
set -u
pr=$1; min=$2; R=Avarok-Cybersecurity/glance
sha=$(gh pr view "$pr" -R $R --json headRefOid --jq .headRefOid) || exit 1
runs() { gh api "repos/$R/commits/$sha/check-runs?per_page=100" --jq "$1"; }
sleep 60
until [ "$(runs '.check_runs|length')" -ge "$min" ] && [ "$(runs '[.check_runs[]|select(.status!="completed")]|length')" = 0 ]; do sleep 30; done
runs '.check_runs[]|[.name,.conclusion]|@tsv'
bad=$(runs '[.check_runs[]|select(.conclusion!="success" and .conclusion!="skipped" and .conclusion!="neutral")]|length') || exit 1
[ "$bad" = 0 ] || { echo "REFUSED $pr: $bad check(s) not green on $sha"; exit 1; }
[ "$(gh pr view "$pr" -R $R --json headRefOid --jq .headRefOid)" = "$sha" ] || { echo "REFUSED $pr: head moved"; exit 1; }
. "$(dirname "$0")/merge-rules.sh"
files=$(gh api "repos/$R/pulls/$pr/files?per_page=100" --paginate --jq '.[].filename') || exit 1
if printf '%s\n' "$files" | touches_shared_files; then shared=1; else shared=0; fi
behind=$(gh api "repos/$R/compare/main...$sha" --jq .behind_by) || exit 1
[ "$(merge_decision "$shared" "$behind")" = merge ] || { echo "REFUSED $pr: touches shared generated/known/COMPAT files and its head is $behind commit(s) behind main; merge main, let CI run, gate again"; exit 1; }
gh pr merge "$pr" -R $R --squash --match-head-commit "$sha" && echo "MERGED $pr at $sha"

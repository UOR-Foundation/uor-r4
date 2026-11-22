#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
repo=$(realpath "${2:?run-owned main Git repository}")
rev=${3:?pinned origin/main revision}
test "$(git --git-dir="$repo" rev-parse refs/heads/main)" = "$rev"
printf '%s\n' "$rev" > origin-main-novelty-revision.txt
jq -r '[.[]|.id,.job_value,.home_value,.turns[]]|unique[]' manifest.json > novelty-patterns.txt
git --git-dir="$repo" ls-tree -r "$rev" | awk '$2=="blob" {print $3}' | sort -u > tracked-blob-ids.txt
test -s tracked-blob-ids.txt
# rg returns 1 when there are no matches. Require complete cat-file output.
set +e
git --git-dir="$repo" cat-file --batch < tracked-blob-ids.txt | rg -aFo -f novelty-patterns.txt > origin-main-novelty-hits.txt
statuses=("${PIPESTATUS[@]}")
set -e
printf '%s\n' "cat-file: ${statuses[0]}" "rg: ${statuses[1]}" > novelty-method.txt
test "${statuses[*]}" = "0 1"
test ! -s origin-main-novelty-hits.txt
sha256sum check-novelty.sh novelty-method.txt novelty-patterns.txt tracked-blob-ids.txt origin-main-novelty-{revision,hits}.txt > git-novelty.sha256
sha256sum -c git-novelty.sha256 > git-novelty-check.txt

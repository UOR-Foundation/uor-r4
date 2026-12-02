#!/usr/bin/env bash
# Match the new native ordinary records to the prior physical replay's actual inputs.
set -euo pipefail
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
prior=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets
capture=$(realpath "${1:?complete native arm capture}")
out=$(realpath -m "${2:?new identity receipt directory}")
test "$(hostname -s)" = wick
test -s "$capture/complete.utc"
test "$(sha256sum "$prior/relation-replay-v1/receipt.sha256" | cut -d' ' -f1)" = ece94bc5b4a5d5de128a5d1584f41658c29e1bd6604931e417e353495ee95335
mkdir "$out"
for cohort in dev regress; do
    while IFS=$'\t' read -r fold id; do
        old="$prior/relation-ordinary-v1/matched/$cohort/fold-$fold"
        archive="$old/raw/trace/$id.json"
        current="$capture/native/$cohort/trace/$id.json"
        cmp "$archive" "$current"
        printf '%s\t%s\t%s\t%s\n' "$cohort" "$fold" "$id" "$(sha256sum "$current" | cut -d' ' -f1)"
    done < "$study/panel-v3/$cohort/jobs.tsv"
done > "$out/identical.tsv"
test "$(wc -l < "$out/identical.tsv")" = 528
sha256sum "$capture/SHA256SUMS" "$prior/relation-replay-v1/receipt.sha256" "$out/identical.tsv" > "$out/inputs.sha256"

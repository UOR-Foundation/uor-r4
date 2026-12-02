#!/usr/bin/env bash
set -euo pipefail
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
predecessor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$predecessor/panel-input/predecessor-paths.sh"
baseline=$(realpath "${1:?sealed baseline capture}")
candidate=$(realpath "${2:?sealed candidate capture}")
out=$(realpath -m "${3:?new ordinary identity receipt directory}")
on_wick
[[ $baseline == "$study"/capture-baseline-* && $candidate == "$study"/capture-candidate-* &&
   $out == "$study"/ordinary-identity-v* && ! -e $out ]]
for capture in "$baseline" "$candidate"; do
    (cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
done
mkdir "$out"
for cohort in dev natural fresh regress; do
    case "$cohort" in
        dev) expected=512 ;;
        natural) expected=128 ;;
        fresh) expected=256 ;;
        regress) expected=16 ;;
    esac
    cmp <(awk -v c="$cohort" -F '\t' '$2==c {print $3,$4,$6,$7,$8}' "$baseline/jobs.tsv") \
        <(awk -v c="$cohort" -F '\t' '$2==c {print $3,$4,$6,$7,$8}' "$candidate/jobs.tsv")
    jq -ne --arg cohort "$cohort" --argjson expected "$expected" \
        --slurpfile baseline "$baseline/baseline/$cohort/rows.jsonl" \
        --slurpfile candidate "$candidate/candidate/$cohort/rows.jsonl" '
        if ($baseline|length)!=$expected or ($candidate|map(.id))!=($baseline|map(.id)) or
           ($candidate|map(.id)|unique|length)!=$expected or any($baseline[],$candidate[];.exit!=0)
        then error("incomplete or unequal raw enrollment") else
          [range($expected) as $i | {baseline:$baseline[$i],candidate:$candidate[$i]}] as $pairs |
          ($pairs|map(select(
            (.baseline|del(.record.artifact_sha256))!=(.candidate|del(.record.artifact_sha256)))|.candidate.id)) as $diff |
          {cohort:$cohort,rows:$expected,artifact_hash_diff:([$pairs[]|
            select(.baseline.record.artifact_sha256!=.candidate.record.artifact_sha256)]|length),
           logical_trace_matches:($expected-($diff|length)),trace_differences:$diff}
        end' > "$out/$cohort.json"
done
sha256sum "$0" "$baseline/SHA256SUMS" "$candidate/SHA256SUMS" > "$out/inputs.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
sha256sum "$out/SHA256SUMS"

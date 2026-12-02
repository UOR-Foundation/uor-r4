#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?reconciled Wick run}")
cd "$run"
(cd reconciliation && sha256sum --strict --quiet -c agreement.sha256)
mkdir published
cp results/counts.tsv reconciliation/totals.json reconciliation/contrast-*.json published/
jq '{
 identity,rows,
 fresh:[.arms[]|select(.cohort=="fresh")|{arm,
     exact_first_stops_with_retry:.overall.exact_first_stops_with_retry,
     kept:.overall.exact_first_stops_survived_retry,
     first:(.overall.first|{stops:.stop.exact,repeats:.repeat.exact,exact_pairs,runs_with_off_target_release}),
     returned:(.overall.returned|{stops:.stop.exact,repeats:.repeat.exact,exact_pairs,runs_with_off_target_release})}],
 directions:[.direction_counts[]|select(.cohort=="fresh")],
 successors:[.successor_counts[]|select(.cohort=="fresh")]
}' audit/summary.json > published/address-comparisons.json
jq -c --slurpfile reference panel/frozen/fresh/reference.json -f examples.jq audit/rows/fresh.*.jsonl \
    > published/examples.jsonl
printf 'arm\tscript\tpair\torder\trequested\twording\tretried\tfirst_exact\tfirst_error_offset\tfirst_expected\tfirst_emitted\tfirst_error_source\tfirst_reason\treturned_exact\treturned_error_offset\treturned_expected\treturned_emitted\treturned_error_source\treturned_reason\n' > published/fresh-cases.tsv
for file in results/fresh/*.cases.jsonl; do
    arm=${file##*/}; arm=${arm%.cases.jsonl}
    jq -r --arg arm "$arm" 'def fields: [.exact,.wrong.offset,.wrong.expected,.wrong.actual,.wrong.source,.wrong.reason];
        [$arm,.id,.pair,.order,.completion,.wording,.retry]+(.first|fields)+(.returned|fields)|@tsv' "$file" \
        >> published/fresh-cases.tsv
done
test "$(wc -l < published/fresh-cases.tsv)" -eq 1409
test "$(wc -l < published/examples.jsonl)" -eq 44
(cd published && sha256sum * > published.sha256)

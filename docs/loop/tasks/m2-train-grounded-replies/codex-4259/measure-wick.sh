#!/usr/bin/env bash
set -euo pipefail
cd "$(realpath "${1:?completed Wick run}")"
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd grades && sha256sum --strict --quiet -c grades.sha256)
mkdir results
for group in fresh regress stops; do
    mkdir "results/$group"
    for graded in grades/"$group"/*; do
        arm=${graded##*/}
        (cd "$graded" && sha256sum --strict --quiet -c grade.sha256)
        jq -c --slurpfile raw "raw/$group/$arm/rows.jsonl" -f cases.jq "$graded/rows.json" > "results/$group/$arm.cases.jsonl"
        jq -s -f counts.jq "results/$group/$arm.cases.jsonl" > "results/$group/$arm.counts.json"
    done
done
(cd results
    printf 'group\tarm\tissued\tretried\tfirst_exact\treturned_exact\tfirst_stops\treturned_stops\tfirst_fourths\treturned_fourths\tfirst_pairs\treturned_pairs\tfirst_exact_stops_retried\tstops_kept\tfirst_steps\treturned_steps\tfirst_user_job_through_period\treturned_user_job_through_period\tfirst_user_fourth_through_period\treturned_user_fourth_through_period\n' > counts.tsv
    for group in fresh regress stops; do
        for file in "$group"/*.counts.json; do
            arm=${file##*/}; arm=${arm%.counts.json}
            jq -r --arg g "$group" --arg a "$arm" '.total|[$g,$a,.n,.retries,.first.exact,.returned.exact,
                .first.stops,.returned.stops,.first.fourths,.returned.fourths,.first.pairs,.returned.pairs,
                .exact_stop_retried,.exact_stops_kept,.first.total_steps,.returned.total_steps,
                .first.cursor_through_period,.returned.cursor_through_period,.first.fourth_cursor,.returned.fourth_cursor]|@tsv' \
                "$file" >> counts.tsv
        done
    done
    sha256sum {fresh,regress,stops}/* counts.tsv > results.sha256
)

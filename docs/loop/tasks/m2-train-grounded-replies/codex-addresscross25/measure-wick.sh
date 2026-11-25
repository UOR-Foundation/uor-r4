#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?completed Wick study}")
cd "$run"
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd grades && sha256sum --strict --quiet -c grades.sha256)
mkdir results
for group in fresh regress historical; do
    mkdir "results/$group"
    for graded in grades/"$group"/*; do
        arm=${graded##*/}
        (cd "$graded" && sha256sum --strict --quiet -c grade.sha256)
        jq -c -f cases.jq "$graded/rows.json" > "results/$group/$arm.cases.jsonl"
    done
    for file in results/"$group"/*.cases.jsonl; do
        jq -s --slurpfile baseline "results/$group/baseline.cases.jsonl" -f counts.jq "$file" \
            > "${file%.cases.jsonl}.counts.json"
    done
done
(
    cd results
    for group in fresh regress historical; do
        for file in "$group"/*.counts.json; do
            arm=${file##*/}; arm=${arm%.counts.json}
            jq -r --arg arm "$arm" --arg group "$group" '
              .all as $c | $c.first_and_returned | [$group,$arm,$c.replies,$c.retried,
               .[0].exact,.[1].exact,.[0].stops,.[1].stops,
               $c.exact_stop_kept,$c.exact_stop_first_with_retry,.[0].repeats,.[1].repeats,
               .[0].pairs,.[1].pairs,.[0].steps,.[1].steps,.[0].correct_first_is,.[1].correct_first_is] | @tsv
            ' "$file"
        done
    done > counts.tsv
    sha256sum {fresh,regress,historical}/* counts.tsv > results.sha256
)

#!/usr/bin/env bash
set -euo pipefail
cd "$(realpath "${1:?finished Wick grades and audit}")"
(cd audit && sha256sum --strict --quiet -c audit.sha256)
(cd results && sha256sum --strict --quiet -c results.sha256)
mkdir reconciliation
for cohort in fresh regress stops; do
    for file in results/"$cohort"/*.cases.jsonl; do
        arm=${file##*/}; arm=${arm%.cases.jsonl}
        jq -s --slurpfile other "audit/rows/$cohort.$arm.jsonl" -f reconcile.jq "$file" > "reconciliation/$cohort.$arm.json"
    done
done
jq -es '{streams:length,checked:map(.checked)|add,failures:map(.failures[])|length}' \
    reconciliation/{fresh,regress,stops}.*.json > reconciliation/totals.json
jq -e '.streams==33 and .checked==1760 and .failures==0' reconciliation/totals.json > reconciliation/agreement.check
for v in native job home; do
    for action in correct swapped; do
        jq -s --slurpfile base "results/fresh/$v-native.cases.jsonl" -f contrast.jq "results/fresh/$v-$action.cases.jsonl" \
            > "reconciliation/$v-$action-vs-$v-native.json"
    done
done
for v in job home; do
    for action in native correct swapped; do
        jq -s --slurpfile base "results/fresh/native-$action.cases.jsonl" -f contrast.jq "results/fresh/$v-$action.cases.jsonl" \
            > "reconciliation/$v-$action-vs-native-$action.json"
    done
done
(cd reconciliation && sha256sum *.json agreement.check > agreement.sha256)

#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?graded and independently audited Wick study}")
cd "$run"
(cd audit && sha256sum --strict --quiet -c audit.sha256)
(cd results && sha256sum --strict --quiet -c results.sha256)
mkdir reconciliation
for group in fresh regress historical; do
    for cases in results/"$group"/*.cases.jsonl; do
        arm=${cases##*/}; arm=${arm%.cases.jsonl}
        jq -s --slurpfile independent "audit/rows/$group.$arm.jsonl" -f reconcile.jq "$cases" \
            > "reconciliation/$group.$arm.json"
    done
done
jq -es '{streams:length,checked:(map(.checked)|add),failures:map(.failures[])|length}' \
    reconciliation/{fresh,regress,historical}.*.json > reconciliation/totals.json
jq -e '.streams==33 and .checked==1628 and .failures==0' reconciliation/totals.json > reconciliation/agreement.check
(cd reconciliation && sha256sum *.json agreement.check > agreement.sha256)

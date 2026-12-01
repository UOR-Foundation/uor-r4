#!/usr/bin/env bash
set -euo pipefail
[[ $# == 2 ]] || { echo 'usage: fit-support.sh FINITE_CAPTURE_DIR FINITE_FITTER_DIR' >&2; exit 2; }
capture=$1
fit=$2
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
base=$capture/fitter-parent.jsonl
child=$capture/fitter-reopened.jsonl
requests=$fit/prefixes.jsonl
summary=$fit/summary.json
jq -ncSe \
    --slurpfile fit "$summary" --arg fit_sha "$(sha "$summary")" \
    --slurpfile base "$base" --arg parent_sha "$(sha "$base")" \
    --slurpfile child "$child" --arg cold_sha "$(sha "$child")" \
    --slurpfile requests "$requests" --arg request_sha "$(sha "$requests")" \
    --slurpfile base_parity "$capture/fitter-parent-parity.json" \
    --slurpfile child_parity "$capture/fitter-reopened-parity.json" \
    -f "$(dirname "$(realpath "$0")")/fit-support.jq"

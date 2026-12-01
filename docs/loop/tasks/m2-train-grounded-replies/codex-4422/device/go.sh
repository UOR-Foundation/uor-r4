#!/usr/bin/env bash
# Print exact proposed launch scope after input and device assignment.
set -euo pipefail
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 5 ]] || { echo 'usage: go.sh INPUTS ORDER SHEET GPU_UUID FRESH_OUTPUT' >&2; exit 2; }
inputs=$(realpath "$1")
order=$(realpath "$2")
sheet=$(realpath "$3")
out=$(realpath -m "$5")
[[ $(basename "$inputs") == private-question-span-inputs.* ]]
[[ $(basename "$out") == question-span-fit.* && ! -e "$out" ]]
verify "$source_dir"
verify "$inputs"
jq -n --arg inputs "$inputs" --arg i "$(sha "$inputs/members.sha256")" \
      --arg s "$(sha "$source_dir/members.sha256")" \
      --arg order "$order" --arg o "$(sha "$order")" \
      --arg sheet "$sheet" --arg h "$(sha "$sheet")" --arg uuid "$4" --arg out "$out" '
    {schema:"uor-r4.question-span-go/1",author:"codex",gpu_uuid:$uuid,output:$out,
    inputs:$inputs,inputs_sha256:$i,stage_sha256:$s,order:$order,order_sha256:$o,
    sheet:$sheet,sheet_sha256:$h}'

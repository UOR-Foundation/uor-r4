#!/usr/bin/env bash
set -euo pipefail
umask 077
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 9 ]] || {
    echo 'usage: parity.sh INPUTS INPUTS_SHA RESULTS RESULTS_SHA ARM train|fixture COLD_FEATURES COLD_SHA NEW_REPORT' >&2
    exit 2
}
inputs=$(realpath "$1")
results=$(realpath "$3")
arm=$5
split=$6
cold=$(realpath "$7")
report=$(realpath -m "$9")
[[ $arm == aligned || $arm == permuted || $arm == zero ]]
[[ $split == train || $split == fixture ]]
[[ ! -e "$report" ]]
verify "$source_dir"
check_sha "$2" "$inputs/members.sha256"
check_sha "$4" "$results/members.sha256"
check_sha "$8" "$cold"
verify "$inputs"
verify "$results"
jq -e --arg sha "$2" --arg stage "$(sha "$source_dir/members.sha256")" \
    '.inputs_sha256==$sha and .stage_sha256==$stage' "$results/GO.json" >/dev/null
words="$results/$arm.words"
if [[ $arm == zero ]]; then words="$inputs/zero.words"; fi
cold_adapted=$(mktemp)
trap 'rm -f "$cold_adapted"' EXIT
dual_feature_wire "$cold" > "$cold_adapted"
"$source_dir/interval-fit" verify-device "$inputs/$split.features.jsonl" "$cold_adapted" geometry \
    "$words" "$results/$arm.$split.scores" > "$report"

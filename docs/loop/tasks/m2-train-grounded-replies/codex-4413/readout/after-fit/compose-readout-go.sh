#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
source "$stage/common.sh"
[[ $# == 10 && $(hostname -s) == wick ]] || {
    echo 'usage: compose-readout-go.sh FIT_RUN FIT_RECEIPT_MANIFEST MANIFEST_SHA FIT_GO GO_SHA FIT_FIT FIT_SHA ISSUER AUTHOR NEW_READOUT_DIR' >&2
    exit 2
}
run=$1; receipt=$2; receipt_sha=$3; fit_go=$4; gs=$5; fit_fit=$6; fs=$7; issuer=$8; author=$9; out=${10}
direct_child "$run"; direct_child "$out"
[[ -d "$run" && ! -e "$out" && -n "$issuer" && -n "$author" ]]
verify_fit_receipt "$run" "$receipt" "$receipt_sha"
[[ $(cat "$run/exit-code") == 0 ]]
pin "$fit_go" "$gs"; pin "$fit_fit" "$fs"
pin "$run/authorization.go.json" "$gs"; pin "$run/authorization.fit.json" "$fs"
[[ $(jq -er .out "$fit_go") == "$run" ]]
verify_stage "$FIT_SOURCE" "$FIT_MEMBERS"
verify_stage "$READOUT" "$READOUT_MEMBERS"
source "$FIT_SOURCE/launch-checks.sh"
host="$FIT_SOURCE/target/host/release/v4-real-kv-fitter"
bin="$FIT_SOURCE/target/device/release/v4-real-kv-fitter"
verify_host "$FIT_SOURCE" "$FIT_MEMBERS" "$fit_go" "$gs" "$fit_fit" "$fs" "$host"
"$host" check-release "$fit_go" "$gs" "$fit_fit" "$fs" "$bin" "$FIT_SOURCE/dispatch.sh" >/dev/null
parent=$(jq -er .parent.path "$fit_go")
[[ $(jq -er .parent.sha256 "$fit_go") == "$PARENT_SHA" ]]
pin "$parent" "$PARENT_SHA"
packet=$(dirname "$(jq -er .packet_members.path "$fit_go")")
candidates=$(jq -er .candidates.path "$fit_go")
[[ $(jq -er .tokenizer.path "$fit_go") == "$TOKENIZER" ]]
pin "$TOKENIZER" "$TOKENIZER_SHA"
fit_binary_sha=$(jq -er .binary.sha256 "$fit_go")
sums='{}'
checkpoints=$(jq -cn --argjson p "$(file_pin "$parent" "$PARENT_SHA")" '{frozen:$p}')
summary_args=()
for arm in "${FITTED_ARMS[@]}"; do
    path="$run/$arm"
    sum=$(hash "$path/summary.json")
    cp=$(jq -er .checkpoint_sha256 "$path/summary.json")
    ledger=$(jq -er .step_ledger_sha256 "$path/summary.json")
    pin "$path/checkpoint.bin" "$cp"
    pin "$path/steps.jsonl" "$ledger"
    summary_args+=("$path" "$sum")
    sums=$(jq -c --arg arm "$arm" --arg sum "$sum" '.[$arm]=$sum' <<<"$sums")
    checkpoints=$(jq -c --arg arm "$arm" --argjson pin "$(file_pin "$path/checkpoint.bin" "$cp")" '.[$arm]=$pin' <<<"$checkpoints")
done
checked=$("$host" compare "$packet" "$candidates" "$TOKENIZER" "$gs" "$fs" "$fit_binary_sha" "${summary_args[@]}")
cmp -- "$run/cross-arm.json" <(printf '%s\n' "$checked")
fit_scope=$(jq -e -f "$READOUT/fit-readout-gate.jq" <<<"$checked")
jq -c '{ordinary_weight_contrast_scope,directional_weight_contrast_eligible}' <<<"$fit_scope" >&2
ordinary_binary="$READOUT/target-device/release/kv-sequential-driver"
native_pins=$(hash "$READOUT/native-pins.json")
sequential=$(cat "$READOUT/finite-pin.json")
jq -n --arg issuer "$issuer" --arg author "$author" --arg out "$out" \
  --arg members "$READOUT_MEMBERS" --arg native "$native_pins" --argjson sequential "$sequential" \
  --argjson fg "$(file_pin "$fit_go" "$gs")" --argjson ff "$(file_pin "$fit_fit" "$fs")" \
  --argjson binary "$(file_pin "$ordinary_binary" "$(hash "$ordinary_binary")")" \
  --argjson summaries "$sums" --argjson checkpoints "$checkpoints" '
  {schema:"uor-r4.kv-linear-ordinary-go/1",scope:"two-article-natural-train-only",decision:"PROPOSED-NOT-AUTHORIZED",
   issued_by:$issuer,author:$author,cap:32,members_sha256:$members,native_pins_sha256:$native,sequential_finite:$sequential,
   fit_go:$fg,fit_fit:$ff,summaries:$summaries,checkpoints:$checkpoints,binary:$binary,out:$out}'

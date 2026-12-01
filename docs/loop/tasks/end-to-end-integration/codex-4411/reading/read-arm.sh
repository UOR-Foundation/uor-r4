#!/usr/bin/env bash
# Summarize a completed 4411 TRAIN capture without calling a model or changing the run.
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: read-arm.sh WICK_STAGE ARM NEW_OUTPUT_DIR' >&2; exit 2; }
stage=$(realpath "$1")
arm=$2
out=$3
case "$arm" in frozen|write|query|joint|exchanged) ;; *) exit 2;; esac
script=$(dirname "$(realpath "$0")")
go="$stage/release-v2/GO.json"
run="$stage/train-run-v1"
frozen="$run/frozen/ordinary/capture.jsonl"
dir="$run/$arm"
capture="$dir/ordinary/capture.jsonl"
trace="$dir/recurrent-trace.jsonl"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
[[ $(sha "$go") == 81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba ]]
truth=$(jq -er '.pins.truth.path' "$go")
projection=$(jq -er '.pins.projection.path' "$go")
model=$(cat "$dir/checkpoint.sha256")
[[ $(sha "$projection") == "$(pin projection)" ]]
[[ $(sha "$truth") == "$(pin truth)" && $(sha "$frozen") == 3d86d33a9abbd912937c16e11aaacd32261cd3d0e7b143e1ba5e6644115df9bf ]]
if [[ $arm == frozen ]]; then
    [[ $model == "$(pin parent)" ]]
else
    mask=$arm; [[ $arm != exchanged ]] || mask=joint
    [[ $(sha "$dir/fit/checkpoint.bin") == "$model" ]]
    jq -e --arg mask "$mask" --arg model "$model" --arg parent "$(pin parent)" '
        .arm==$mask and .steps==768 and .parent_sha256==$parent and .checkpoint_sha256==$model and
        .protected_bytes_and_moments_verified==true and .supervised_ids==20928 and .finite==false' "$dir/fit/summary.json" >/dev/null
fi
capture_sha=$(sha "$capture")
trace_sha=$(sha "$trace")
jq -e --arg cp "$model" --arg capture "$capture_sha" --arg proj "$(pin projection)" --arg stock "$(pin stock)" '
    .rows==96 and .checkpoint_sha256==$cp and .ordinary_capture_sha256==$capture and
    .projection_sha256==$proj and .stock_cubin_sha256==$stock and .stock_self_fed_cuda_matches==true' "$dir/free-parity.json" >/dev/null
jq -e --arg cp "$model" --arg trace "$trace_sha" --arg probes "$(pin probes)" '
    .rows==96 and .checkpoint_sha256==$cp and .physical_sha256==$trace and
    .requests_sha256==$probes and .original_id_carry_shift_match==true' "$dir/recurrent-parity.json" >/dev/null
mkdir "$out"
jq -n --arg arm "$arm" --arg model "$model" --arg capture "$capture_sha" \
    --argjson boundaries "$(jq -er .state_boundaries "$dir/free-parity.json")" \
    --slurpfile t "$truth" --slurpfile f "$frozen" --slurpfile a "$capture" -f "$script/arm-summary.jq" > "$out/ordinary.json"
jq -n --slurpfile truth "$truth" --slurpfile observed "$capture" \
    -f "$script/distinguishing-id.jq" > "$out/choices.json"
jq -n --arg arm "$arm" --arg capture_sha "$capture_sha" --arg trace_sha "$trace_sha" \
    --slurpfile truth "$truth" --slurpfile cap "$capture" --slurpfile trace "$trace" \
    -f "$script/matched-history.jq" > "$out/state.json"
jq -n --arg arm "$arm" --arg model "$model" --arg capture "$capture_sha" \
    --slurpfile t "$truth" --slurpfile p "$projection" --slurpfile a "$capture" \
    -f "$script/outside-suffix.jq" > "$out/outside-suffix.json"
(cd "$out"; sha256sum ordinary.json choices.json state.json outside-suffix.json > members.sha256; sha256sum --strict --quiet -c members.sha256)

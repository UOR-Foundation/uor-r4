#!/usr/bin/env bash
# [codex] Use immutable release paths. Only the scorer reads the label files.
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: run-wick.sh RELEASE_JSON SHA256 NEW_OUTPUT' >&2; exit 2; }
release=$1
out=$3
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
test "$(sha "$release")" = "$2"
jq -e '.schema=="uor-r4.4404-capture/1" and .gpu=="GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41" and .cap==32' "$release" >/dev/null
jq -r '.pins | to_entries[] | .value.sha256+"  "+.value.path' "$release" | sha256sum --strict --quiet -c -
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$release"; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$release"; }
test "$(sha "$0")" = "$(pin dispatch)"
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"' EXIT
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
export CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
client=$(path client)
chat=$(path chat)
observer=$(path observer)
grade=$(path grade)
tokenizer=$(path tokenizer)
for ver in original current; do
  binary="$chat"
  if [[ $ver == original ]]; then binary=$(path archived_chat); fi
  "$client" guard "$(path guard_model)" "$(pin guard_model)" "$tokenizer" "$(path primary_projection)" "$(pin primary_projection)" 32 "$binary" "$out/guard-$ver"
done
cmp "$out/guard-original/capture.jsonl" "$out/guard-current/capture.jsonl"
for panel in primary crossover; do
  dir="$out/$panel"
  mkdir "$dir"
  proj=$(path "${panel}_projection")
  blind=$(path "${panel}_boundaries")
  truth=$(path "${panel}_truth")
  probes=$(path "${panel}_probes")
  go="$dir/observer-go.json"
  jq -cn --arg gpu_uuid "$CUDA_VISIBLE_DEVICES" --arg observer_sha256 "$(pin instrumented_cubin)" --arg observer_driver_sha256 "$(pin observer)" --arg projection_sha256 "$(sha "$blind")" --arg stock_sha256 "$(pin stock_cubin)" '$ARGS.named+{schema:"uor-r4.4404-eval/1"}' > "$go"
  for arm in band0 band1; do
    base="$dir/$arm"
    mkdir "$base"
    model=$(path "$arm")
    obsargs=("$go" "$(sha "$go")" "$blind" "$arm" "$model" "$(path stock_cubin)" "$(path instrumented_cubin)")
    "$observer" preflight "${obsargs[@]}" > "$base/preflight.json"
    "$client" ordinary "$model" "$(pin "$arm")" "$tokenizer" "$proj" "$(sha "$proj")" 32 "$chat" "$base/ordinary"
    "$client" parity "$model" "$(pin "$arm")" "$tokenizer" "$proj" "$(sha "$proj")" 32 "$(path stock_cubin)" "$(pin stock_cubin)" "$base/ordinary/capture.jsonl" > "$base/stock-parity.json"
    "$observer" capture "${obsargs[@]}" "$base/observation.json"
    jq -c '.rows[]|{id,prefix_u16le_sha256,winner,carry_i32le_sha256,shift_hist_i32le_sha256,pkm_slots_by_layer_head}' "$base/observation.json" > "$base/reads.jsonl"
    "$(path portable)" "$model" "$(pin "$arm")" "$blind" "$(sha "$blind")" "$base/reads.jsonl" "$(sha "$base/reads.jsonl")" > "$base/read-parity.json"
    "$grade" grade "$tokenizer" "$proj" "$truth" "$probes" "$(sha "$probes")" "$base/observation.json" "$base/ordinary/capture.jsonl" > "$base/grade.json"
    jq -e --arg arm "$arm" --arg cp "$(pin "$arm")" '.schema=="uor-r4.4404-question-grade/1" and .condition==$arm and .checkpoint_sha256==$cp' "$base/grade.json" >/dev/null
    jq -n --slurpfile observed "$base/observation.json" --slurpfile result "$base/grade.json" -f "$(path read_changes)" > "$base/read-changes.json"
  done
done
(cd "$out"; find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256; sha256sum --strict --quiet -c members.sha256; sha256sum members.sha256 > SEALED)

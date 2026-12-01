#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: run-wick.sh GO.json SHA256 NEW_RUN' >&2; exit 2; }
go=$1
out=$3
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
[[ $(sha "$go") == "$2" && $(jq -er .schema "$go") == uor-r4.4406-run/1 ]]
[[ $(sha "$0") == "$(pin dispatch)" ]]
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"' EXIT
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT UOR_4406_VERIFIED_CHECKPOINT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
trainer=$(path trainer)
parent=$(path parent)
audit=$(path audit)
ordinary=$(path client)
requests=$(path requests)
aligned=$(path aligned)
swapped=$(path swapped)
stock=$(path stock)
proj=$(path projection)
record(){ echo "$(date -u +%FT%TZ) $*"; }
capture(){
 local dir=$1 model=$2 model_sha=$3
 local g="$dir/features-go.json"
 jq --arg cp "$model_sha" '.checkpoint_sha256=$cp' "$(path feature_go)" > "$g"
 local features_args=("$g" "$(sha "$g")" "$requests" "$model" "$stock" "$(path feature_cubin)")
 "$(path feature_driver)" preflight "${features_args[@]}" > "$dir/features-preflight.json"
 "$(path feature_driver)" capture "${features_args[@]}" "$dir/features.jsonl"
 "$audit" elections "$model" "$requests" "$dir/features.jsonl" "$aligned" "$swapped" > "$dir/teacher.json"
}
record controls
"$trainer" --planted > "$out/kernel-planted.json"
"$audit" plant "$parent" "$out/plant-data"
"$trainer" "$parent" "$out/plant-data/features.jsonl" "$out/plant-data/labels.jsonl" "$out/plant-fit"
"$audit" weights "$parent" "$out/plant-fit/checkpoint.bin" > "$out/plant-weights.json"
"$audit" check-plant "$out/plant-fit/checkpoint.bin" "$out/plant-data" > "$out/plant-result.json"
record parent
mkdir "$out/frozen"
capture "$out/frozen" "$parent" "$(pin parent)"
for arm in aligned swapped; do
 record fit "$arm"
 mkdir "$out/$arm"
 "$trainer" "$parent" "$out/frozen/features.jsonl" "$(path "$arm")" "$out/$arm/fit"
 model="$out/$arm/fit/checkpoint.bin"
 "$audit" weights "$parent" "$model" > "$out/$arm/weights.json"
 capture "$out/$arm" "$model" "$(jq -er '.checkpoint_sha256' "$out/$arm/weights.json")"
done
for arm in frozen aligned swapped; do
 model="$parent"
 model_pin=$(pin parent)
 if [[ $arm != frozen ]]; then
   model="$out/$arm/fit/checkpoint.bin"
   model_pin=$(jq -er '.checkpoint_sha256' "$out/$arm/weights.json")
 fi
 export UOR_4406_VERIFIED_CHECKPOINT="$model_pin"
 record ordinary "$arm"
 args=("$model" "$model_pin" "$(path tokenizer)" "$proj" "$(pin projection)" 32)
 "$ordinary" ordinary "${args[@]}" "$(path chat)" "$out/$arm/ordinary"
 record parity "$arm"
 "$ordinary" parity "${args[@]}" "$stock" "$(pin stock)" "$out/$arm/ordinary/capture.jsonl" > "$out/$arm/parity.json"
done
"$(path panel)" grade "$(dirname "$proj")" 32 "$out/frozen/ordinary" "$out/aligned/ordinary" "$out/swapped/ordinary" "$out/grade.json"
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$out"; find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256; sha256sum --quiet --strict -c members.sha256; sha256sum members.sha256 > SEALED)

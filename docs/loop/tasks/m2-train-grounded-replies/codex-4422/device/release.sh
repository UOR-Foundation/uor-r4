#!/usr/bin/env bash
# Call only after an independent FIT and assignment of the exact GPU.
set -euo pipefail
umask 077
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 4 ]] || { echo 'usage: release.sh GO GO_SHA INDEPENDENT_FIT FIT_SHA' >&2; exit 2; }
go=$(realpath "$1")
review=$(realpath "$3")
check_sha "$2" "$go"
check_sha "$4" "$review"
jq -e --arg go "$2" '.schema=="uor-r4.question-span-fit/1" and .go_sha256==$go and
    .verdict=="FIT" and (.reviewer | type=="string" and test("[^[:space:]]")) and
    (.reviewer | ascii_downcase) != "codex"' "$review" >/dev/null
jq -e '.schema=="uor-r4.question-span-go/1" and .author=="codex" and
    (.gpu_uuid | test("^GPU-[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$"))' "$go" >/dev/null
gpu_uuid=$(jq -er .gpu_uuid "$go")
inputs=$(realpath "$(jq -er .inputs "$go")")
out=$(realpath -m "$(jq -er .output "$go")")
[[ $(basename "$inputs") == private-question-span-inputs.* ]]
[[ $(basename "$out") == question-span-fit.* && ! -e "$out" ]]
stage_sha=$(jq -er .stage_sha256 "$go")
check_sha "$stage_sha" "$source_dir/members.sha256"
check_sha "$(jq -er .inputs_sha256 "$go")" "$inputs/members.sha256"
check_sha "$(jq -er .order_sha256 "$go")" "$(jq -er .order "$go")"
check_sha "$(jq -er .sheet_sha256 "$go")" "$(jq -er .sheet "$go")"
verify "$source_dir"
verify "$inputs"
check_sha "$cuda_sha" "$source_dir/interval-cuda"
jq -e --arg stage "$stage_sha" '.stage_sha256==$stage' "$inputs/provenance.json" >/dev/null
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
info=$(nvidia-smi -i "$gpu_uuid" --query-gpu=name,uuid,compute_cap --format=csv,noheader,nounits)
[[ "$info" == "NVIDIA GeForce RTX 4090, $gpu_uuid, 8.9" ]]
busy=$(nvidia-smi -i "$gpu_uuid" --query-compute-apps=pid --format=csv,noheader,nounits)
[[ -z "$busy" ]]
unset LD_PRELOAD LD_LIBRARY_PATH
export CUDA_VISIBLE_DEVICES="$gpu_uuid"
mkdir "$out"
cd "$out"
cp "$go" GO.json
cp "$review" FIT.json
printf '%s\n' "$info" > device.txt
mkdir repeat
begin=$(date +%s)
bin="$source_dir/interval-cuda"
rows=$(jq -er .trained_rows "$inputs/roster.json")
swapped=$(jq -er .permuted_rows "$inputs/roster.json")
for arm in aligned permuted; do
    labels=actual
    permuted=0
    if [[ $arm == permuted ]]; then
        labels=permuted
        permuted=$swapped
    fi
    "$bin" train "$inputs/train.tape" "$labels" "$arm.words" "$arm.stats.json"
    "$bin" train "$inputs/train.tape" "$labels" "repeat/$arm.words" "repeat/$arm.stats.json"
    cmp "$arm.words" "repeat/$arm.words"
    cmp "$arm.stats.json" "repeat/$arm.stats.json"
    [[ $(wc -c < "$arm.words") == 8192 ]]
    jq -e --argjson n "$rows" --argjson p "$permuted" '
        .epochs==32 and .opportunities==32*$n and .rows_permuted==$p and .payload_bytes==8192
    ' "$arm.stats.json" >/dev/null
done
sha256sum aligned.words permuted.words > frozen.sha256
for arm in aligned permuted zero; do
    words="$out/$arm.words"
    if [[ $arm == zero ]]; then words="$inputs/zero.words"; fi
    for split in train fixture; do
        "$bin" eval "$inputs/$split.eval.tape" "$words" "$arm.$split.scores"
    done
done
jq -n --argjson seconds "$(( $(date +%s) - begin ))" --arg cuda_sha "$cuda_sha" '
    {elapsed_seconds:$seconds,cuda_sha256:$cuda_sha,fit_and_fixture_only:true}
' > execution.json
seal
sha members.sha256

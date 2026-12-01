#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 7 ]] || { echo 'usage: repeat-v4-wick.sh GO.json GO_SHA256 FIT.md FIT_SHA256 ORDER.md ORDER_SHA256 NEW_RUN' >&2; exit 2; }
go=$1
fit=$3
order=$5
out=$7
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }

[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" && $(sha "$order") == "$6" && -s $order ]]
[[ $(jq -er .schema "$go") == uor-r4.4406-integer-division-recovery/1 ]]
rg -Fx "GO SHA-256 $2" "$fit" >/dev/null
rg -Fx "ORDER SHA-256 $6" "$fit" >/dev/null
rg -Fx 'Disposition: PASS for the narrow v4 differential repeat.' "$fit" >/dev/null
[[ $(sha "$0") == "$(pin dispatch)" ]]
jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
actual_cubin=$(strings "$(path trainer)" | rg -o '/mnt/plexpool[^ ]*answer-fit\.sm_89\.cubin' | sort -u)
[[ $actual_cubin == "$(path cubin)" ]]
rg -Fx 'MUFU.RCP' "$(path positive_v3_rejected_txt)" >/dev/null
test ! -s "$(path production_rejected_txt)"
mkdir "$out"
sha256sum -- "$go" "$fit" "$order" > "$out/authorization.sha256"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; printf "%s\n" "$rc" > "$out/exit-code"' EXIT

export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT UOR_4406_VERIFIED_CHECKPOINT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"

trainer=$(path trainer)
parent=$(path parent)
audit=$(path audit)
version=$("$trainer" --version)
[[ $version == 'v4-native-answer-fit single-election-v4' ]]
printf '%s\n' "$version" > "$out/version"
compare(){
 local name=$1 expected=$2 actual=$3
 cmp -- "$expected" "$actual"
 printf '%s\t%s\n' "$name" "$(sha "$actual")" >> "$out/equality.tsv"
}

"$trainer" --planted > "$out/kernel-planted.json"
compare kernel-planted "$(path reference_kernel_plant)" "$out/kernel-planted.json"
"$trainer" "$parent" "$(path planted_features)" "$(path planted_labels)" "$out/planted-fit"
"$audit" weights "$parent" "$out/planted-fit/checkpoint.bin" > "$out/planted-weights.json"
"$audit" check-plant "$out/planted-fit/checkpoint.bin" "$(dirname "$(path planted_features)")" > "$out/planted-result.json"
jq -e '.passed == true' "$out/planted-result.json" >/dev/null
compare planted-result "$(path reference_plant_result)" "$out/planted-result.json"

verify_outputs(){
 local name=$1 dir=$2 member key
 for member in checkpoint.bin steps.jsonl sweeps.jsonl row-deltas.jsonl; do
   key=${member%%.*}
   key=${key//-/_}
   compare "$name/$member" "$(path "reference_${name}_$key")" "$dir/$member"
 done
 jq -e --arg cubin "$(pin cubin)" --arg parent "$(pin parent)" '
   .fitter_revision == "single-election-v4" and .cubin_sha256 == $cubin and .input_sha256 == $parent
   and .initial_and_final_gpu_raw_dots_match_pinned_host_arithmetic
   and .all_online_rivals_ranks_and_ties_match_score_oracle
   and .initial_stock_winners_match_capture and .frozen_bytes_verified
 ' "$dir/summary.json" >/dev/null
}
verify_outputs planted "$out/planted-fit"

for arm in aligned swapped; do
 date -u +%FT%TZ > "$out/$arm-STARTED"
 "$trainer" "$parent" "$(path features)" "$(path "$arm")" "$out/$arm"
 verify_outputs "$arm" "$out/$arm"
 date -u +%FT%TZ > "$out/$arm-ENDED"
done
[[ $(wc -l < "$out/equality.tsv") == 14 ]]
[[ $(sha "$(path cubin)") == "$(pin cubin)" && $(sha "$trainer") == "$(pin trainer)" ]]
date -u +%FT%TZ > "$out/EQUALITY-PASSED"

(
 cd "$out"
 find . -type f -print0 | sort -z | xargs -0 sha256sum --
) > "$out/../$(basename "$out")-members.sha256"

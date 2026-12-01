#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
[[ "$(hostname -s)" == wick ]]
runner=$(realpath "${1:?verified replay binary}")
runnerpin=${2:?replay binary SHA-256}
coord=$(realpath "${3:?sealed natural release capture plus ordinary captures}")
served=$(realpath "${4:?sealed ordinary outputs root}")
servedpin=${5:?trusted served manifest SHA-256}
out=${6:?fresh rollout output directory}
[[ "$out" == "$r/"* ]]; mkdir "$out"; cd "$out"
carry="$r/20261128-codex-compact-human-carry"
cubin="$carry/run/probe-final.sm89.cubin"
compact="$carry/run/device-v2"
model="$r/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
modelpin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
cubinpin=8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713
natural="$r/20261128-codex-4376-action-data.XfO8stsp/sealed/cases"
explicit="$r/20261128-codex-4374-panel.MYIRjSH0/cases"
previous="$r/20261128-codex-4375-census.4cNcNWJR/cases"
prior="$r/20261128-codex-4375-supp.Hn8JiBR0/frozen"
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c - >> inputs.log; }
check "$runnerpin" "$runner"
check "$modelpin" "$model"
check "$cubinpin" "$cubin"
check 060656123fbbf80d9498db30d9ee2d799eb3a642768836b0e1b2d1ed5804c6d9 "$compact"
check f999791f82a8251a541e8068694b8f85bd0988993fd2f1324813c0a3d27d8011 "$natural/members.sha256"
check b1ab9897266b001b1c0b4cb558069f10031ca681da000c90171e77ff345bf041 "$explicit/members.sha256"
check f1a154477a36a093e185ef5a46353f400e1a4769a97feb07a548fbaa8a78396f "$previous/members.sha256"
check 8069bef0a107e5a9b83f111d06e5e5619b7056c9bf9e28d7cd98391786e4f120 "$coord/device/members.sha256"
check "$servedpin" "$served/members.sha256"
check 3a3174e33d0b2bc9495c632fc12ff498c2e70627e9cbe1b823ed51ae9346406a "$prior/natural/cuda.jsonl"
check 5f55d0e08b49608990d3bdbbf980c0011b48a8eccd91136583031e1411cb035b "$prior/regression/cuda.jsonl"
for dir in "$natural" "$explicit" "$previous" "$coord/device" "$served"; do
    (cd "$dir" && sha256sum --strict --status -c members.sha256)
done
test -s "$coord/device/COMPLETE"
test -s "$served/COMPLETE"
jq -e --arg pin "$modelpin" --arg cubin "$cubinpin" '
    .artifact_sha256==$pin and .cubin_sha256==$cubin and .cap==1 and .gpu_cc==[8,9]'     "$coord/device/device.json" >/dev/null
args=("$cubin" "$model" "$served" "$natural" "$explicit" "$previous" "$coord/device/cuda.jsonl" "$prior")
"$runner" --check "${args[@]}" > preflight.json
jq -e '.verified_release_inputs == 373' preflight.json >/dev/null
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || exit 75
nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
test "$(wc -l <device.csv)" -eq 1; grep -q 'RTX 4090.*8.9' device.csv
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
"$compact" --finite "$cubin" > finite.json
jq -e '.finite=="PASS" and .finite_transitions_checked==27 and .label_independence' finite.json >/dev/null
date -u +%FT%TZ > start
status=0
"$runner" "${args[@]}" > replay.jsonl 2> replay-summary.json || status=$?
date -u +%FT%TZ > end
printf '%s\n' "$status" > status
sha256sum device.csv preflight.json finite.json inputs.log replay.jsonl replay-summary.json start end status > members.sha256
sha256sum --strict --status -c members.sha256
test "$status" -eq 0
jq -e --arg pin "$modelpin" --arg cubin "$cubinpin" '
    .checked==373 and .mismatches==0 and .artifact_sha256==$pin and .cubin_sha256==$cubin and .gpu_cc==[8,9]'     replay-summary.json >/dev/null
date -u +%FT%TZ > COMPLETE

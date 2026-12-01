#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
here=$(dirname "$(realpath "$0")")
r=/mnt/plexpool/uor-r4-corpus/runs
w=$(realpath "${1:?private coordinator}")
cases=$(realpath "${2:?sealed cases}")
pin=${3:?cases manifest SHA-256}
phase=${4:?capture, serve or tail}
[[ "$w" == "$r/20261128-codex-4377."* && "$cases" == "$r/20261128-codex-4377-data."* ]]
prior="$r/20261128-codex-4376-actions.MKjkci3O"
carry="$r/20261128-codex-compact-human-carry"
cubin="$carry/run/probe-final.sm89.cubin"
cubinpin=8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713
export CHAT="$r/20261128-codex-4376-client.4ifH2r75/target/release/uor-chat"
export ALIGNED="$prior/fit/aligned.bin" EXCHANGED="$prior/fit/exchanged.bin"
export ALIGNED_PIN=5ed58584f5b679244d0e0efbcc07816e784e216db726428377efdc429c4e3388
export EXCHANGED_PIN=71e48a9fc81322fae40eb579c6ef13e938eb7df23fa1fa799a7d9e18eaa690c2
export MODEL="$r/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
modelpin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
export MANIFEST="$r/20261128-codex-matched-human-weights/zero/cold/manifest.json"
export MANIFEST_PIN=275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f
export TOKENIZER="$r/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
score="$HOME/uor-r4/local/codex/release-head-4376/release-head-cuda"
fixture="$HOME/uor-r4/local/codex/release-head-4376/fixture-v1"
witness="$prior/score-parity/witness"

check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c -; }
hash(){ sha256sum "$1" | cut -d' ' -f1; }
seal() {
    cd "$1"
    find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --status -c members.sha256
    date -u +%FT%TZ > COMPLETE
}
verify() {
    test -s "$1/COMPLETE"
    (cd "$1" && sha256sum --strict --status -c members.sha256)
}
lock_gpu() {
    exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || exit 75
    nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
    test "$(wc -l < device.csv)" -eq 1; grep -q 'RTX 4090.*8.9' device.csv
    bash "$here/require-idle.sh"
    export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
}
check "$pin" "$cases/members.sha256"
(cd "$cases" && sha256sum --strict --status -c members.sha256)
test "$(wc -l <"$cases/cases.jsonl")" -eq 32
test "$(wc -l <"$cases/pairs.jsonl")" -eq 16
check "$modelpin" "$MODEL"
check "$cubinpin" "$cubin"
check "$ALIGNED_PIN" "$ALIGNED"
check "$EXCHANGED_PIN" "$EXCHANGED"
case "$phase" in
  capture)
    bash "$here/capture.sh" "$cases" "$pin" "$w/device"
    bash "$here/features.sh" "$cases" "$w/device/cuda.jsonl" "$w/features" 0 contrast
    out="$w/scores"; mkdir "$out"; cd "$out"
    check 8ae0568852ab451ad41ca4db77e7316fafe607f42c4b45922703daacddafe5d9 "$score"
    check a4c57f189c7c0c38d160c40fc3b699f0c84649af627cab6a6f073fd6a11f214d "$witness"
    check b252fb7f6eb94cc05a554ade7ef2bfeeaa28566a9f5ea4259fe01baf67cba1dd "$fixture/eval.tsv"
    check 0548d12f61e2973aea81f1a540399c8ba37a358280b961e5d010cd526eb2c280 "$fixture/head.bin"
    check da620215fe78bc9c56d19b75452d5a7126745f5c0c64e15c6f2e37ee39a35f46 "$fixture/expected.tsv"
    lock_gpu
    "$score" score "$modelpin" "$(hash "$fixture/eval.tsv")" "$fixture/head.bin" "$fixture/eval.tsv" finite.tsv
    cmp finite.tsv "$fixture/expected.tsv"
    for arm in aligned exchanged; do
        head="$prior/fit/$arm.bin"
        "$score" score "$modelpin" "$(hash "$w/features/score.tsv")" "$head" "$w/features/score.tsv" "$arm.tsv"
        test "$(wc -l <"$arm.tsv")" -eq 32
        "$witness" parity "$modelpin" "$head" "$w/features/score.tsv" "$arm.tsv" > "$arm.parity.txt"
    done
    seal "$out"
    ;;
  serve)
    check e3543aaac64ed7c72d7894272bf08f9c86bf1add9900e0ad2449fe58ad32cf75 "$CHAT"
    check "$MANIFEST_PIN" "$MANIFEST"
    check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$TOKENIZER"
    verify "$w/device"; verify "$w/scores"
    out="$w/served"
    mkdir "$out"; mkdir "$out/contrast"
    jq -er '. as $row | ["native","aligned","exchanged"][] as $arm |
      [((10000+$row.id)|tostring|.[1:]),$row.claim_pin,$arm,$row.source_range[1],$row.claim.authority.prefix_sha256] | @tsv' \
      "$cases/cases.jsonl" > "$out/contrast/schedule.tsv"
    test "$(wc -l <"$out/contrast/schedule.tsv")" -eq 96
    xargs -P 6 -n 5 bash "$here/serve.sh" row contrast "$cases" "$out" < "$out/contrast/schedule.tsv"
    seal "$out"
    out="$w/grades"; mkdir "$out"
    grader="$w/grade-build/grader"
    (cd "$w/grade-build" && sha256sum --strict --status -c binary.sha256)
    "$grader" "$MODEL" "$TOKENIZER" "$cases" "$w/device/cuda.jsonl" "$w/served/contrast" contrast 0 \
        "$w/scores/aligned.tsv" "$w/scores/exchanged.tsv" "$ALIGNED_PIN" "$EXCHANGED_PIN" > "$out/rows.json"
    jq -ne --slurpfile grades "$out/rows.json" --slurpfile features "$w/features/features.json" \
        --slurpfile device "$w/device/cuda.jsonl" -f "$here/metrics.jq" > "$out/pairs.json"
    seal "$out"
    ;;
  tail)
    verify "$w/device"; verify "$w/served"; verify "$w/grades"
    out="$w/tail"; mkdir "$out"; cd "$out"
    replay="$w/tail-build/replay"
    sha256sum --strict --status -c "$w/tail-build/build.sha256"
    args=("$cubin" "$MODEL" "$w/served" "$cases" "$w/device/cuda.jsonl")
    "$replay" --check "${args[@]}" > preflight.json
    jq -e '.verified_release_inputs == 96' preflight.json >/dev/null
    lock_gpu
    "$replay" "${args[@]}" > replay.jsonl 2> replay-summary.json
    jq -e --arg pin "$modelpin" --arg cubin "$cubinpin" '
       .checked==96 and .mismatches==0 and .artifact_sha256==$pin and .cubin_sha256==$cubin and .gpu_cc==[8,9]
    ' replay-summary.json >/dev/null
    seal "$out"
    ;;
  *) exit 64 ;;
esac

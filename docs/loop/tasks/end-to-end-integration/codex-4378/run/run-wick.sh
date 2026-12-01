#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
here=$(dirname "$(realpath "$0")")
runs=/mnt/plexpool/uor-r4-corpus/runs
coord=$(realpath "${1:?private coordinator}")
cases=$(realpath "${2:?sealed cases}")
case_pin=${3:?trusted cases manifest SHA-256}
phase=${4:?train, reserve, serve or tail}
[[ "$coord" == "$runs/20261128-codex-4378."* && "$cases" == "$runs/20261128-codex-4378"* ]]
carry="$runs/20261128-codex-compact-human-carry"
cubin="$carry/run/probe-final.sm89.cubin"
cubin_pin=8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713
model="$runs/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
model_pin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
manifest="$runs/20261128-codex-matched-human-weights/zero/cold/manifest.json"
manifest_pin=275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f
tokenizer="$runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
score="$HOME/uor-r4/local/codex/release-head-4376/release-head-cuda"
fixture="$HOME/uor-r4/local/codex/release-head-4376/fixture-v1"
witness="$runs/20261128-codex-4376-actions.MKjkci3O/score-parity/witness"

check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c -; }
hash(){ sha256sum "$1" | cut -d' ' -f1; }
seal() (
    cd "$1"
    find . -type f ! -path ./members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --status -c members.sha256
    date -u +%FT%TZ > COMPLETE
)
verify() (
    cd "$1"
    test -s COMPLETE
    sha256sum --strict --status -c members.sha256
)
lock_gpu() {
    exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || exit 75
    nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
    test "$(wc -l < device.csv)" -eq 1; grep -q 'RTX 4090.*8.9' device.csv
    bash "$here/require-idle.sh"
    export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
}
check_scoring() {
    check 8ae0568852ab451ad41ca4db77e7316fafe607f42c4b45922703daacddafe5d9 "$score"
    check a4c57f189c7c0c38d160c40fc3b699f0c84649af627cab6a6f073fd6a11f214d "$witness"
    check b252fb7f6eb94cc05a554ade7ef2bfeeaa28566a9f5ea4259fe01baf67cba1dd "$fixture/eval.tsv"
    check 0548d12f61e2973aea81f1a540399c8ba37a358280b961e5d010cd526eb2c280 "$fixture/head.bin"
    check da620215fe78bc9c56d19b75452d5a7126745f5c0c64e15c6f2e37ee39a35f46 "$fixture/expected.tsv"
}
capture() {
    local split=$1 count=$2 first=$3 output="$coord/$1"
    mkdir "$output" "$output/input"
    jq -ec --arg split "$split" 'select(.split==$split)' "$cases/cases.jsonl" > "$output/input/cases.jsonl"
    jq -esc --argjson first "$first" --argjson n "$count" '
      [.[].id]==[range(2*$first-1;2*$first-1+2*$n)]' "$output/input/cases.jsonl" >/dev/null
    for time in early late; do
        pair_file=pairs.jsonl
        if [[ "$time" == early ]]; then pair_file=early-pairs.jsonl; fi
        jq -ec --arg split "$split" 'select(.split==$split)' "$cases/$pair_file" > "$output/input/$time-pairs.jsonl"
        jq -esc --argjson first "$first" --argjson n "$count" '
          [.[].pair_id]==[range($first;$first+$n)]' "$output/input/$time-pairs.jsonl" >/dev/null
    done
    printf '%s\n' "$case_pin" > "$output/input/original-case-pin"
    seal "$output/input"
    for time in early late; do
        bash "$here/capture.sh" "$output/input" "$(hash "$output/input/members.sha256")" "$output/$time-device" "$time-pairs.jsonl"
        jq -se --slurpfile cases "$output/input/cases.jsonl" --arg time "$time" \
            -f "$here/features.jq" "$output/$time-device/cuda.jsonl" > "$output/$time.features.json"
        jq -er '.[] | [.id,.carry[]] | @tsv' "$output/$time.features.json" > "$output/$time.score.tsv"
        if [[ "$split" == train ]]; then
            for label in aligned exchanged; do
                jq -er --arg label "$label" '
                    .[] | [.id,(if (.condition=="stop")==($label=="aligned") then 0 else 1 end),.carry[]] | @tsv
                ' "$output/$time.features.json" > "$output/$time-$label.train.tsv"
            done
        fi
    done
    seal "$output"
}
score_rows() {
    local source=$1 arm=$2 time=${2%%-*}
    local input="$coord/$source/$time.score.tsv" head="$coord/fit/$arm.bin"
    "$score" score "$model_pin" "$(hash "$input")" "$head" "$input" "$arm.tsv"
    "$witness" parity "$model_pin" "$head" "$input" "$arm.tsv" > "$arm.parity.txt"
    jq -Rs -f "$here/fit-metrics.jq" "$arm.tsv" > "$arm.pairs.json"
    test "$(wc -l < "$arm.tsv")" -eq "$(wc -l < "$input")"
}

check "$case_pin" "$cases/members.sha256"
(cd "$cases" && sha256sum --strict --status -c members.sha256)
test "$(wc -l < "$cases/cases.jsonl")" -eq 96
test "$(wc -l < "$cases/pairs.jsonl")" -eq 48
test "$(wc -l < "$cases/early-pairs.jsonl")" -eq 48
check "$model_pin" "$model"
check "$cubin_pin" "$cubin"

arms=(early-aligned early-exchanged late-aligned late-exchanged)
case "$phase" in
    train)
        capture train 32 1
        verify "$coord/train"
        mkdir "$coord/fit"; cd "$coord/fit"
        check_scoring
        check a4f84a0306cdda17a423bae13ffe5daa32d2c8842558c436bfe54aab29287907 "$coord/verify-head"
        check f549563be3fb5ade032fcc1ff1ed74a381b76704714aa3b5085d3c1b02ac1da3 "$coord/verify-head.rs"
        check 8d1d00e6c4ae2ed0c70910932d89ca38e61e7f74d5f8787cb8f6f7b2add85fa8 "$fixture/train.tsv"
        lock_gpu
        sha256sum "$fixture/train.tsv" > finite-input.sha256
        "$score" fit "$model_pin" "$(hash "$fixture/train.tsv")" "$fixture/train.tsv" finite.bin
        cmp finite.bin "$fixture/head.bin"
        "$score" score "$model_pin" "$(hash "$fixture/eval.tsv")" "$fixture/head.bin" "$fixture/eval.tsv" finite.tsv
        cmp finite.tsv "$fixture/expected.tsv"
        bad_pin=$(printf '%064d' 0)
        if "$score" score "$model_pin" "$bad_pin" "$fixture/head.bin" "$fixture/eval.tsv" invalid-digest.tsv > invalid-digest.stdout 2> invalid-digest.stderr; then exit 1; fi
        test ! -e invalid-digest.tsv
        if "$score" score "$model_pin" "$(hash "$fixture/train.tsv")" "$fixture/head.bin" "$fixture/train.tsv" invalid-label.tsv > invalid-label.stdout 2> invalid-label.stderr; then exit 1; fi
        test ! -e invalid-label.tsv
        for arm in "${arms[@]}"; do
            input="$coord/train/$arm.train.tsv"
            awk 'NF!=514 || $1!=NR || ($2!=0 && $2!=1){exit 1} {n[$2]++} END{if(n[0]!=32 || n[1]!=32)exit 1}' "$input"
            /usr/bin/time -f '%e' -o "$arm.fit-seconds" \
                "$score" fit "$model_pin" "$(hash "$input")" "$input" "$arm.bin"
            test "$(wc -c < "$arm.bin")" -eq 4188
            "$coord/verify-head" "$model_pin" "$(hash "$input")" "$input" "$arm.bin" > "$arm.fit-readback.txt"
        done
        sha256sum "${arms[@]/%/.bin}" > frozen-heads.sha256
        sha256sum --strict --status -c frozen-heads.sha256
        for arm in "${arms[@]}"; do score_rows train "$arm"; done
        seal "$coord/fit"
        ;;
    reserve)
        verify "$coord/fit"
        (cd "$coord/fit" && sha256sum --strict --status -c frozen-heads.sha256)
        capture reserve 16 33
        verify "$coord/reserve"
        mkdir "$coord/scores"; cd "$coord/scores"
        check_scoring
        lock_gpu
        for arm in "${arms[@]}"; do score_rows reserve "$arm"; done
        seal "$coord/scores"
        ;;
    serve)
        chat=$(realpath "${5:?new client executable}")
        chat_pin=${6:?trusted executable SHA-256}
        verify "$coord/reserve"; verify "$coord/fit"; verify "$coord/scores"
        check "$chat_pin" "$chat"
        check "$manifest_pin" "$manifest"
        check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer"
        mkdir "$coord/served" "$coord/served/reserve"
        output="$coord/served/reserve"
        jq -er '. as $row | ["native","early-aligned","early-exchanged","late-aligned","late-exchanged"][] as $arm |
          [((10000+$row.id)|tostring|.[1:]),$row.claim_pin,$arm,$row.source_range[1],$row.claim.authority.prefix_sha256] | @tsv' \
          "$coord/reserve/input/cases.jsonl" > "$output/schedule.tsv"
        test "$(wc -l < "$output/schedule.tsv")" -eq 160
        export coord cases output chat manifest manifest_pin model tokenizer
        xargs -P 6 -n 5 bash "$here/serve-row.sh" < "$output/schedule.tsv"
        seal "$coord/served"
        mkdir "$coord/grades"
        (cd "$coord/grade-build" && sha256sum --strict --status -c source.sha256 && sha256sum --strict --status -c binary.sha256)
        "$coord/grade-build/grader" "$model" "$tokenizer" "$coord/reserve/input" \
            "$coord/reserve/early-device/cuda.jsonl" "$coord/reserve/late-device/cuda.jsonl" \
            "$output" "$coord/scores" "$coord/fit" > "$coord/grades/rows.json"
        jq -e 'length==160' "$coord/grades/rows.json" >/dev/null
        seal "$coord/grades"
        ;;
    tail)
        verify "$coord/reserve"; verify "$coord/served"; verify "$coord/grades"
        mkdir "$coord/tail"; cd "$coord/tail"
        sha256sum --strict --status -c "$coord/tail-build/build.sha256"
        replay="$coord/tail-build/replay"
        args=("$cubin" "$model" "$coord/served" "$coord/reserve/input" "$coord/reserve/late-device/cuda.jsonl")
        "$replay" --check "${args[@]}" > preflight.json
        jq -e '.verified_release_inputs==160' preflight.json >/dev/null
        lock_gpu
        "$replay" "${args[@]}" > replay.jsonl 2> replay-summary.json
        jq -e --arg pin "$model_pin" --arg cubin "$cubin_pin" '
          .checked==160 and .mismatches==0 and .artifact_sha256==$pin and .cubin_sha256==$cubin and .gpu_cc==[8,9]
        ' replay-summary.json >/dev/null
        seal "$coord/tail"
        ;;
    *) exit 64 ;;
esac

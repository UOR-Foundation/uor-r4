#!/usr/bin/env bash
set -euo pipefail
umask 077

usage() {
    echo 'usage: run-wick.sh check BUILT_SCORER | run-wick.sh run BUILT_SCORER ORDINARY_COUNT_CLIENT DEPLOYED_DIR GO_EVAL GO_SHA NEW_WICK_DIR' >&2
    exit 64
}
[[ $# -ge 1 ]] || usage
mode=$1
shift
test "$(hostname -s)" = wick
runs=/mnt/plexpool/uor-r4-corpus/runs
weights=$runs/20261128-codex-matched-human-weights
prior=$runs/20261128-codex-grounded-opposed-replication
tools=$runs/20261128-codex-4380.f8bJahlc/integer-build
intake=$weights/zero/intake
calibration=$weights/zero/calibration/intake-sS0YSMEF
tape=$intake/train.jsonl
roles=$intake/role-and-source.jsonl
evaluator=$intake/matched-human-eval
cubin=$intake/serving.sm89.cubin
base=$intake/base.uorbfy03
cli=$prior/audit/uor-chat
tok=$prior/intake/inputs/tokenizer.json
readout=$calibration/readout-v2
fixture=$calibration/historical.json
gpu=$tools/replay
cold=$tools/table
zero=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
paired=1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e
zero_checkpoint=$weights/zero/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03
paired_checkpoint=$weights/paired/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03

pin() { printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c -; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pins() {
    pin 04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072 "$tape"
    pin 23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c "$roles"
    pin 504e9f8aaf52e328798718d84cb395f9608fdddc586605bdeb58da45541e1f89 "$evaluator"
    pin 8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713 "$cubin"
    pin 20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589 "$base"
    pin 15d5856ebf19200021700f77166a4caa641896c5f54ef0dbec279e0cc70a77e2 "$cli"
    pin a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tok"
    pin b7871a9caea7a7a72b72acff3192784bf51a40875df476e184ebdf338d161ee1 "$readout"
    pin dcc3019546fd1fe6e272aa71a64d694db2754b946bc82638f64b19671e47d04d "$fixture"
    pin accd156723b15fe600231a89035f151cf26126fb521ac82d00dc35d615770e4d "$gpu"
    pin b44546a442596b7c1473cc4769f9bc3cec63c8c49eaeaaca78be833a2cde8ef2 "$cold"
    pin "$zero" "$zero_checkpoint"
    pin "$paired" "$paired_checkpoint"
}

if [[ "$mode" == check ]]; then
    [[ $# == 1 ]] || usage
    pins
    "$1" check-train "$tape" "$roles" "$tok"
    exit
fi

[[ "$mode" == run && $# == 6 ]] || usage
scorer=$(realpath -- "$1")
ordinary=$(realpath -- "$2")
deployed=$(realpath -- "$3")
go=$(realpath -- "$4")
go_sha=$5
out=$(realpath -m -- "$6")
driver=$(realpath -- "$0")
[[ "$out" == "$runs/"* ]]
mkdir -- "$out"
cd -- "$out"
pin "$go_sha" "$go" > go-check.log
cp -- "$go" GO-EVAL.json
jq -e --arg scorer "$(sha "$scorer")" --arg driver "$(sha "$driver")" --arg ordinary "$(sha "$ordinary")" '
    .schema == "uor-r4.4381-eval-release/1" and .unit == 4381 and .lab == "codex"
    and .decision == "run-released-train-only" and .scorer_sha256 == $scorer and .driver_sha256 == $driver
    and .ordinary_count_sha256 == $ordinary
    and .v3_gpu_evidence == "fresh-wick"
    and (.fit_sha256 | test("^[0-9a-f]{64}$"))
    and (.fit_path | type == "string" and startswith("/"))
    and (.table_sha256 | test("^[0-9a-f]{64}$"))
    and (.manifest_sha256 | test("^[0-9a-f]{64}$"))
' GO-EVAL.json >/dev/null
fit=$(jq -er .fit_path GO-EVAL.json)
pin "$(jq -er .fit_sha256 GO-EVAL.json)" "$fit" >> go-check.log
cp -- "$fit" FIT-EVAL.md
table_pin=$(jq -er .table_sha256 GO-EVAL.json)
manifest_pin=$(jq -er .manifest_sha256 GO-EVAL.json)
pin "$table_pin" "$deployed/table.bin" > deployed-check.log
pin "$manifest_pin" "$deployed/manifest.json" >> deployed-check.log
pin a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$deployed/tokenizer.json" >> deployed-check.log
jq -e --arg table "$table_pin" '
    .format == "UORESC01" and .table == "table.bin" and .table_sha256 == $table
    and .tokenizer == "tokenizer.json" and .tokenizer_sha256 == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    and .eos_id == 1 and .order_limit == 64
' "$deployed/manifest.json" >/dev/null
pins > intake.log
"$scorer" check-train "$tape" "$roles" "$tok" > original-role-check.json
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0

exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || { echo 'Wick GPU lease occupied' >&2; exit 75; }
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version --format=csv,noheader > device.csv
grep -q 'RTX 4090.*8.9' device.csv
test "$(wc -l < device.csv)" -eq 1
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi --query-gpu=uuid,memory.used --format=csv,noheader,nounits > preflight-memory.csv
awk -F, 'NF != 2 || $2 !~ /^[[:space:]]*[0-9]+[[:space:]]*$/ || $2+0 > 32 { exit 1 } END { if (NR != 1) exit 1 }' preflight-memory.csv
test "$(cut -d, -f1 preflight-memory.csv)" = "$(cut -d, -f2 device.csv | tr -d ' ')"
export UOR_LAB=codex

timed() {
    local log=$1
    shift
    printf '%s\0' "$@" > "$log.argv.nul"
    /usr/bin/time -f 'elapsed_s=%e\nmax_rss_kib=%M' -o "$log.time" "$@" > "$log.stdout" 2> "$log.stderr"
}
date -u +%FT%TZ > started
timed calibration "$readout" gpu-calibration "$cubin" "$fixture" "$base"
pin 823d2ec6550959b25c9aba3ab6a04bcdaa9ec2af5a29a70f47c4e94a16ecdf49 calibration.stdout > calibration-check.log
v3_source=$(jq -er .v3_gpu_evidence GO-EVAL.json)
for arm in zero paired; do
    case "$arm" in
        zero)
            checkpoint=$zero_checkpoint
            digest=$zero
            seal=f61b1682f99b290ed549929a4ca0a63cfbff677d0178f6f3da044026018bd685
            saved_report=d6fae8001f5fbd90a9864c694048b569a9502005ce8ac69fd4d3d3156868877d
            saved_rows=7ef837c8a977925b276aaa0232ba446b83b67c3d34a6f9e229c2d31f722c680e
            calibration_seal=9df9e8bae6bc420e08a0d7a09cbbac6b731494947c9316233d1c14f4fb095663
            ;;
        paired)
            checkpoint=$paired_checkpoint
            digest=$paired
            seal=9c2129be90dd40af0badcc401b1be243ebfa8f83941d0d93b83b8baf8ab7e8ae
            saved_report=e7d58cc1de922cb7a25067aabb5126b7beb2bf2e1b56a9177eb0cd4d6241ea1e
            saved_rows=bf6d1fd00487726cf99574f2571cac410ef6351f2b4d5fa54c5ea3483e776eeb
            calibration_seal=e0bcd55470c6c7ab883e8cfd5bf5079a60f37914a69a2a75c978a4bc791323a3
            ;;
    esac
    mkdir -- "$arm"
    original=$weights/$arm/received/verified/matched-human-weights
    postflight=$weights/$arm/calibration/verified/matched-human-weights-calibration
    (
        pin "$seal" "$original/members.sha256"
        pin "$saved_report" "$original/eval/report.json"
        pin "$saved_rows" "$original/eval/rows.jsonl"
        pin "$calibration_seal" "$postflight/members.sha256"
        cmp "$original/device.csv" "$postflight/device.csv"
        pin 823d2ec6550959b25c9aba3ab6a04bcdaa9ec2af5a29a70f47c4e94a16ecdf49 "$postflight/calibration.json"
        test -f "$original/COMPLETE"
        test -f "$postflight/COMPLETE"
        test "$(cat "$original/status")" = 0
        test "$(cat "$postflight/status")" = 0
    ) > "$arm/original-proof.log"
    timed "$arm/gpu" "$evaluator" gpu "$tape" "$roles" "$cubin" "$checkpoint" "$digest" "$arm" "$out/$arm/gpu"
    uuid=$(sed -n '1s/^[^,]*, GPU-\([^,]*\),.*/\1/p' device.csv | tr -d '-')
    if cmp -s "$original/eval/rows.jsonl" "$arm/gpu/rows.jsonl"; then
        echo exact > "$arm/historical-rows-comparison"
    else
        echo raw-differs > "$arm/historical-rows-comparison"
        projection='{id,pair,side,prefix_u16le_sha256,emitted,stop}'
        jq -cS "$projection" "$original/eval/rows.jsonl" > "$arm/historical-projection.jsonl"
        jq -cS "$projection" "$arm/gpu/rows.jsonl" > "$arm/fresh-projection.jsonl"
        cmp "$arm/historical-projection.jsonl" "$arm/fresh-projection.jsonl"
        echo trajectory-identical >> "$arm/historical-rows-comparison"
    fi
    test "${#uuid}" -eq 32
    rows=$(sha "$arm/gpu/rows.jsonl")
    jq -e --arg arm "$arm" --arg model "$digest" --arg rows "$rows" --arg uuid "$uuid" '
        .arm == $arm and .step == 3422 and .artifact_sha256 == $model and .rows_sha256 == $rows
        and .gpu_uuid == $uuid and .split == "train" and .count == 178 and .cap == 128 and .held_release_sha256 == null
    ' "$arm/gpu/report.json" >/dev/null
    timed "$arm/cold" "$evaluator" cold "$tape" "$roles" "$cli" "$tok" "$checkpoint" "$digest" "$out/$arm/gpu" "$rows" "$out/$arm/cold"
done
timed count-and-comparison "$scorer" score "$tape" "$roles" "$deployed" "$table_pin" "$manifest_pin" "$gpu" "$cold" "$ordinary" \
    "$out/zero" "$zero" "$out/paired" "$paired" "$out/score"
test -s score/comparison.json
jq -e --arg v3 "$v3_source" '. + {v3_gpu_evidence:$v3, v3_cold_replayed:true}' score/comparison.json > comparison.json
find . -type f ! -name members.sha256 ! -name COMPLETE -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
date -u +%FT%TZ > COMPLETE
sha256sum comparison.json members.sha256

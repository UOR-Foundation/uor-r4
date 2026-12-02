#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
base=/mnt/plexpool/uor-r4-corpus/runs
root="$base/20261125-codex-governing-source-pairs"
old="$base/20261125-codex-within-prompt-scope-margin"
signed="$base/20261125-codex-bound-instruction-state"
build="$root/relation-build-v1"
methods="$build/source/docs/loop/tasks/m2-train-grounded-replies/codex-4283/relation"
prior_device="$old/device-build-v1"
lock="$prior_device/source/codex-4281/fit/device-wick.sh"
rust="$build/target/release/governor-relation-diagnostic"
gpu="$build/governor-relation-sm89"
export CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0
verify() ( cd "$1" && sha256sum --quiet --strict -c "${2:-SHA256SUMS}"; )
seal() (
    cd "$1"
    test ! -e SHA256SUMS
    find . -type f ! -name .seal.pending -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > .seal.pending
    mv .seal.pending SHA256SUMS
)
sha() { sha256sum "$1" | cut -d' ' -f1; }
mode=${1:?build, finite, finite-inner, score, or score-inner}
case "$mode" in
build)
    verify "$prior_device"
    (cd "$build" && sha256sum --quiet --strict -c source.sha256)
    /usr/local/cuda/bin/nvcc --version > "$build/compiler.txt"
    CARGO_TARGET_DIR="$build/target" "$HOME/.cargo/bin/cargo" build --offline --locked --release \
        --manifest-path "$methods/Cargo.toml"
    /usr/local/cuda/bin/nvcc --std=c++17 -O3 -gencode arch=compute_89,code=sm_89 \
        -I "$prior_device/source" "$methods/physical.cu" -o "$gpu"
    (cd "$build" && sha256sum source.sha256 compiler.txt governor-relation-sm89 target/release/governor-relation-diagnostic > SHA256SUMS)
    ;;
finite)
    out="$root/relation-finite-${2:?positive version}"
    bash "$lock" "$out-lease" bash "$methods/run-wick.sh" finite-inner "$out"
    ;;
finite-inner)
    out=${2:?fresh finite directory}
    test "$out" = "$root/relation-finite-${out##*-}"
    verify "$build"
    (cd "$build" && sha256sum --quiet --strict -c source.sha256)
    "$rust" fixture "$out"
    "$gpu" "$out/model.words" "$out/prepared/geometry.bin" "$out/costs.bin"
    "$rust" report "$out/prepared" "$out/costs.bin" "$out/costs.bin" "$out/report"
    "$rust" check-fixture "$out"
    sha256sum "$build/SHA256SUMS" "$prior_device/SHA256SUMS" > "$out/inputs.sha256"
    seal "$out"
    ;;
score)
    version=${2:?positive version}
    finite=${3:?sealed finite directory}
    reference_sha=${4:?frozen reference digest}
    train_sha=${5:?frozen TRAIN SHA256SUMS digest}
    fit_sha=${6:?sealed fit SHA256SUMS digest}
    [[ "$version" =~ ^v[1-9][0-9]*$ ]]
    out="$root/relation-score-$version"
    bash "$lock" "$out-lease" bash "$(realpath "$0")" score-inner "$out" \
        "$finite" "$reference_sha" "$train_sha" "$fit_sha"
    ;;
score-inner)
    out=${2:?new scored output directory}
    finite=${3:?sealed finite directory}
    reference_sha=${4:?frozen reference digest}
    train_sha=${5:?frozen TRAIN SHA256SUMS digest}
    fit_sha=${6:?frozen fit SHA256SUMS digest}
    test "$out" = "$root/relation-score-${out##*-}"
    panel="$root/held/primary/panel-v1"
    reference="$panel/fresh/reference.json"
    train="$root/train-v1"
    fit="$root/fit-v1"
    eb="$root/export-baseline-v1"
    ec="$root/export-candidate-v1"
    codec="$signed/custody-v1/signed/tokenizer.json"
    verify "$build"
    (cd "$build" && sha256sum --quiet --strict -c source.sha256)
    test "$(sha "$finite/SHA256SUMS")" = 2769fd24ef5f25295966b8e1188472fb589de50d24f210a35f9baf64ebe130c3
    for input in "$finite" "$prior_device" "$panel" "$train" "$eb" "$ec" "$root/before-v1" "$root/after-v1"; do
        verify "$input"
    done
    verify "$fit" GPU-FIT.sha256
    test "$(sha "$reference")" = "$reference_sha"
    test "$(sha "$train/SHA256SUMS")" = "$train_sha"
    test "$(sha "$fit/GPU-FIT.sha256")" = "$fit_sha"
    test "$(sha "$codec")" = a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
    cmp "$eb/export/queries.bin" "$ec/export/queries.bin"
    mkdir "$out"
    "$rust" prepare-train "$train/scope-pairs.bin" "$train/annotations.jsonl" "$out/train"
    "$rust" prepare-held "$eb/export/queries.bin" "$reference" "$codec" "$out/held"
    for cohort in train held; do
        result="$out/$cohort"
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$result/baseline.time" \
            "$gpu" "$train/baseline.words" "$result/geometry.bin" "$result/baseline.costs"
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$result/candidate.time" \
            "$gpu" "$fit/primary.words" "$result/geometry.bin" "$result/candidate.costs"
        "$rust" report "$result" "$result/baseline.costs" "$result/candidate.costs" "$result/report"
    done
    jq -ne --argjson held false --slurpfile rows "$out/train/report/endpoints.jsonl" \
        --slurpfile b "$root/before-v1/rows.jsonl" --slurpfile c "$root/after-v1/rows.jsonl" \
        -f "$methods/crosscheck.jq" > "$out/train/crosscheck.json"
    jq -ne --argjson held true --slurpfile rows "$out/held/report/endpoints.jsonl" \
        --slurpfile b "$eb/export/source-inventory.jsonl" --slurpfile c "$ec/export/source-inventory.jsonl" \
        -f "$methods/crosscheck.jq" > "$out/held/crosscheck.json"
    sha256sum "$build/SHA256SUMS" "$finite/SHA256SUMS" "$prior_device/SHA256SUMS" \
        "$panel/SHA256SUMS" "$reference" "$train/SHA256SUMS" "$fit/GPU-FIT.sha256" "$codec" "$0" \
        "$eb/SHA256SUMS" "$ec/SHA256SUMS" "$root/before-v1/SHA256SUMS" "$root/after-v1/SHA256SUMS" \
        > "$out/inputs.sha256"
    seal "$out"
    ;;
*) exit 64 ;;
esac

#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
here=$(cd "$(dirname "$0")" && pwd)
old=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
root=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
test "$(findmnt -no FSTYPE --target "$root")" = zfs
export CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0
build="$root/census-build-v1"
case ${1:?build, finite, census, gate or verify} in
build)
    (cd "$old/device-build-v1" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$build"
    src="$build/source"
    cp -R "$old/device-build-v1/source" "$src"
    include="$src/codex-4281/fit/scope-margin-library.cuh"
    # Keep the fitted operators, bounds and address compaction exactly as measured.
    # Only the old standalone entry point needs a new name in this binary.
    test "$(grep -c '^int main(' "$src/codex-4281/fit/device.cu")" = 1
    sed 's/^int main(/int original_fitter_main(/' "$src/codex-4281/fit/device.cu" > "$include"
    cp "$here/census.cu" "$build/"
    /usr/local/cuda/bin/nvcc --version > "$build/compiler.txt"
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$build/build.time" \
        /usr/local/cuda/bin/nvcc --std=c++17 -O3 -gencode arch=compute_89,code=sm_89 \
        -I "$src/codex-4281/fit" "$build/census.cu" -o "$build/source-census"
    (cd "$build" && sha256sum source-census census.cu source/codex-42*/fit/device.cu \
        source/codex-4281/fit/scope-margin-library.cuh compiler.txt build.time > SHA256SUMS)
    ;;
finite|census)
    (cd "$build" && sha256sum --strict --quiet -c SHA256SUMS)
    out=$(realpath -m "${2:?fresh output root}")
    mkdir "$out"
    if [[ $1 == finite ]]; then
        fixture="$old/device-finite-v1"
        (cd "$fixture" && sha256sum --strict --quiet -c SHA256SUMS)
        for input in baseline fit; do
            "$build/source-census" "$fixture/$input.words" "$fixture/train.bin" > "$out/$input.jsonl"
            jq -s -f "$here/summary.jq" "$out/$input.jsonl" > "$out/$input.json"
        done
        # One separable address error and one irreducible tie per registered family.
        jq -en --slurpfile b "$out/baseline.json" --slurpfile c "$out/fit.json" '
          $b[0].unique_paired_geometries==2 and $b[0].objective==
            {both_strict:0,strict_sides:0,clipped_margin:-128,tied_sides:16} and
          $c[0].objective=={both_strict:8,strict_sides:16,clipped_margin:128,tied_sides:16}' >/dev/null
        if "$build/source-census" "$fixture/baseline.words" "$fixture/malformed.bin" > "$out/malformed.log" 2>&1; then exit 1; fi
        grep -q 'repeated ordered tuple address' "$out/malformed.log"
    else
        banks=$(realpath "${3:?fitted words}")
        packet=$(realpath "${4:?TRAIN packet}")
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$out/census.time" \
            "$build/source-census" "$banks" "$packet" > "$out/rows.jsonl"
        jq -s -f "$here/summary.jq" "$out/rows.jsonl" > "$out/summary.json"
        sha256sum "$banks" "$packet" "$build/source-census" "$here/summary.jq" > "$out/inputs.sha256"
    fi
    (cd "$out" && sha256sum ./* > SHA256SUMS)
    ;;
gate)
    jq -e '.unique_paired_geometries >= 64 and (.families|length)==8 and
      ([.families[]|select((.per_side|length)==2 and all(.per_side[];.strictly_lost>0))]|length)>=4' \
      "${2:?baseline summary}" >/dev/null
    ;;
verify)
    jq -ens --slurpfile b "${2:?baseline census}" --slurpfile c "${3:?candidate census}" \
      --slurpfile f "${4:?physical fit log}" '
      ($f|map(select(.fold==8))|first) as $p |
      select($p.before==$b[0].objective and $p.after==$c[0].objective and
        $p.unique_pair_signatures==$b[0].unique_paired_geometries and $p.pairs==$b[0].pairs) |
      {pairs:$p.pairs,unique_paired_geometries:$p.unique_pair_signatures,
       before:$p.before,after:$p.after,independent_pooled_rescore:true}'
    ;;
*) exit 64 ;;
esac

#!/usr/bin/env bash
# Read canonical Wick fit evidence. Output TSV to stdout; never write under RUN.
set -euo pipefail
export LC_ALL=C
[[ $# == 1 ]] || { echo 'usage: verify-output.sh WICK_RUN_ROOT' >&2; exit 64; }
run=$(realpath -e "$1")
here=$(dirname "$(realpath "$0")")
fit="$run/full-fit"
out="$fit/fit"
cd "$out"
digest() { sha256sum "$1" | cut -d' ' -f1; }
verify_stage() {
    (
        cd "$1"
        printf '%s  members.sha256\n' "$(<SEALED)" | sha256sum --strict --status -c -
        sha256sum --strict --status -c members.sha256
    )
}
cmp SEALED "$fit/COMPLETE"
cmp identity "$fit/identity"
verify_stage "$out"
cmp expected.mass <(cut -f1,2 global.mass)
cmp expected.mass <(cut -f1,4 "$here/../../codex-4379/evidence/eligible.tsv" | tail -n +2)
printf '3084\n' | cmp - "$fit/progress"
test "$(wc -l < shards.list)" -eq 3084
test "$(find "$fit/shards" -mindepth 1 -maxdepth 1 -type d | wc -l)" -eq 3084
tail -n +2 "$run/input/pilot/shards.tsv" | cut -f1 | sed 's/\.bin$//' |
    cmp - <(sed -e 's|/counts\.cells$||' -e 's|^.*/||' shards.list)
(
    cd "$run/input/pilot"
    sha256sum --strict --status -c "$out/input-panel.sha256"
)
(
    cd "$run/input"
    sha256sum --strict --status -c "$out/input-inventory.sha256"
)
jq -er '.table_sha256 + "  table.bin", .tokenizer_sha256 + "  tokenizer.json"' manifest.json |
    sha256sum --strict --status -c -

updates=$(awk '{n+=$2} END{printf "%.0f\n",n}' expected.mass)
printf 'stage\tshards\ttier_updates\tcells\tcell_bytes\tdevice_peak_bytes\tseconds\tpeak_host_kib\n'
while IFS= read -r cells; do
    dir=$(dirname "$cells")
    [[ $dir == "$fit/shards/"* && $cells == "$dir/counts.cells" ]]
    verify_stage "$dir"
    gpu_dev=$(sed -n 's/.*explicit_peak_device_bytes=\([0-9]*\).*/\1/p' "$dir/gpu.log")
    read -r gpu_sec gpu_rss < "$dir/gpu.time"
    read -r audit_sec audit_rss < "$dir/audit.time"
    cell_bytes=$(stat -c%s "$cells")
    awk -v gpu_dev="$gpu_dev" -v gpu_sec="$gpu_sec" -v gpu_rss="$gpu_rss" \
        -v audit_sec="$audit_sec" -v audit_rss="$audit_rss" -v cell_bytes="$cell_bytes" '
        {votes+=$2; cells+=$3}
        END{if(NR!=9 || !gpu_dev || !gpu_rss || !audit_rss) exit 1;
            printf "%.0f\t%.0f\t%.0f\t%d\t%s\t%d\t%s\t%d\n",
            votes,cells,cell_bytes,gpu_dev,gpu_sec,gpu_rss,audit_sec,audit_rss}
    ' "$dir/mass"
done < shards.list | awk -v expected="$updates" '
    {votes+=$1; cells+=$2; bytes+=$3; if ($4>gpu) gpu=$4; gtime+=$5;
     if ($6>grss) grss=$6; atime+=$7; if($8>arss) arss=$8}
    END{if(NR!=3084 || votes!=expected) exit 1;
        printf "shard_gpu\t%d\t%.0f\t%.0f\t%.0f\t%d\t%.2f\t%d\n",NR,votes,cells,bytes,gpu,gtime,grss;
        printf "shard_audit\t%d\t%.0f\t%.0f\t%.0f\t0\t%.2f\t%d\n",NR,votes,cells,bytes,atime,arss}
'
global_cells=$(awk '{n+=$3} END{printf "%.0f\n",n}' global.mass)
global_bytes=$(stat -c%s global.cells)
merge_device=$(sed -n 's/.* gpu_allocated_bytes=\([0-9]*\).*/\1/p' merge.log)
read -r merge_sec merge_rss < merge.time
read -r audit_sec audit_rss < global.audit.time
printf 'merge_gpu\t3084\t%s\t%s\t%s\t%s\t%s\t%s\n' "$updates" "$global_cells" "$global_bytes" "$merge_device" "$merge_sec" "$merge_rss"
printf 'global_audit\t3084\t%s\t%s\t%s\t0\t%s\t%s\n' "$updates" "$global_cells" "$global_bytes" "$audit_sec" "$audit_rss"
printf '\nidentity\tvalue\n'
printf 'fit_seal\t%s\nmanifest_sha256\t%s\ntable_sha256\t%s\n' "$(<SEALED)" "$(digest manifest.json)" "$(digest table.bin)"
cat totals
cat assets.txt
cat merge.log
cat "$run/full.time"

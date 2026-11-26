#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick

study=${1:?Wick study root}
donor=${2:?Wick signed source root}
out=${3:?new output directory on Wick}
tool=${4:?Wick scope-coverage binary}
baseline="$donor/fit-physical-v1/models"
codec="$donor/custody-v1/signed/tokenizer.json"
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
mkdir "$out"

for cohort in dev natural fresh; do
    export_dir="$study/physical-v1/export-baseline-$cohort"
    physical="$study/physical-v1/rank-baseline-$cohort"
    ordinary="$study/physical-v1/link-baseline-$cohort"
    (cd "$export_dir" && sha256sum --strict --quiet -c SHA256SUMS)
    (cd "$physical" && sha256sum --strict --quiet -c SHA256SUMS)
    (cd "$ordinary" && sha256sum --strict --quiet -c SHA256SUMS)
    sha256sum --strict --quiet -c "$physical/inputs.sha256"
    sha256sum --strict --quiet -c "$ordinary/inputs.sha256"
    sha256sum "$export_dir/SHA256SUMS" "$physical/SHA256SUMS" "$ordinary/SHA256SUMS"
done > "$out/input-receipts.sha256"
(cd "$study/device-fit-v1" && sha256sum --strict --quiet -c GPU-FIT.sha256)
(cd "$baseline" && awk '/ordered-all.reader$/ || /fold-8\/ordered-all.d11$/' "$study/train/folds.sha256" |
    sha256sum --strict --quiet -c -)
sha256sum "$study/device-fit-v1/GPU-FIT.sha256" "$study/train/"{stage.json,folds.sha256,scope-pairs.bin,annotations.jsonl} \
    "$tool" "$codec" "$0" >> "$out/input-receipts.sha256"

/usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$out/resources.txt" \
    "$tool" "$study" "$baseline" "$codec" > "$out/report.json" 2> "$out/stderr.log"
jq -e '[.held.dev.coverage.gold.rows,.held.natural.coverage.gold.rows,.held.fresh.coverage.gold.rows]==[512,128,256]' \
    "$out/report.json" > /dev/null
(cd "$out" && sha256sum input-receipts.sha256 report.json resources.txt stderr.log > SHA256SUMS)

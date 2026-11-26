#!/usr/bin/env bash
# Run inside the existing device-wick.sh lock. Each capture is verified separately.
set -euo pipefail
capture=$(realpath "${1:?sealed ordinary capture}")
bridge=$(realpath "${2:?Rust reconstruction bridge}")
device=$(realpath "${3:?AOT SM89 writer readback}")
codec=$(realpath "${4:?bound tokenizer}")
out=$(realpath -m "${5:?new replay directory}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
sha256sum --strict --quiet -c "$capture/artifacts.sha256"
mkdir "$out"
sha256sum "$capture/SHA256SUMS" "$bridge" "$device" "$codec" "$0" > "$out/inputs.sha256"
export CUDA_DISABLE_PTX_JIT=1
"$device" finite > "$out/finite.log"
awk -F '\t' '($1!="stock") && !seen[$1 FS $2]++ {print $1 FS $2}' "$capture/jobs.tsv" |
while IFS=$'\t' read -r arm cohort; do
    lane="$out/$arm-$cohort"
    mkdir "$lane"
    awk -F '\t' -v a="$arm" -v c="$cohort" '$1==a && $2==c {print $3 FS $4 FS $5}' \
        "$capture/jobs.tsv" > "$lane/cases.tsv"
    # The encoder emits id as the first JSON property. Validate it on lookup
    # and verify each parsed record again against its actual model in Rust.
    awk -F '\t' -v dir="$lane" '
        NR==FNR {if ($2 in fold) exit 2; fold[$2]=$1; next}
        {split($0,field,"\""); if (field[2]!="id" || !(field[4] in fold) || seen[field[4]]++) exit 3
         print $0 > (dir "/fold-" fold[field[4]] ".jsonl")}
        END {if(length(seen)!=length(fold)) exit 4}' "$lane/cases.tsv" "$capture/$arm/$cohort/rows.jsonl"
    cut -f1,3 "$lane/cases.tsv" | LC_ALL=C sort -u |
    while IFS=$'\t' read -r fold artifact; do
        leg="$lane/fold-$fold"
        /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$leg.time" \
            "$bridge" "$artifact" "$codec" "$leg.jsonl" "$device" "$leg" > "$leg.log"
        jq -e '.cases>0 and .turns+.unissued==2*.cases and
          .turns==(.native_turns+.unsupported_zero_emission+.source_bound_device_turns)' \
            "$leg/receipt.json" >/dev/null
    done
done
jq -se 'select(length>0) | {folds:length,cases:map(.cases)|add,turns:map(.turns)|add,unissued:map(.unissued)|add,
  source_bound_device_turns:map(.source_bound_device_turns)|add,unsupported_zero_emission:map(.unsupported_zero_emission)|add,
  native_turns:map(.native_turns)|add,original_writer_steps:map(.learned_writer_steps)|add,
  third_releases:map(.verified_releases)|add,signed_tables:(map(.signed_routes_and_rows_sha256)|unique)} |
  select((.signed_tables | length)==1)' "$out"/*/fold-*/receipt.json > "$out/summary.json"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)

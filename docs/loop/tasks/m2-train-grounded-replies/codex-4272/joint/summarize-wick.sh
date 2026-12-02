#!/usr/bin/env bash
# Tabulate the frozen GPU decisions. The family and placement metadata are used only after scoring.
set -euo pipefail
fit=$(realpath "${1:?verified joint fit}")
reference=$(realpath "${2:?matched projection reference}")
out=$(realpath -m "${3:?new readback}")
test "$(hostname -s)" = wick
mkdir "$out"
jq -r '.[] | [.family,.wrapper,.placement] | @tsv' "$reference" > "$out/metadata.tsv"
for arm in independent joint; do
    for split in oof train-full; do
        awk -F '\t' -v OFS='\t' -v arm="$arm" -v cohort="$split" '
            NR==FNR { family[FNR-1]=$1; wrap[FNR-1]=$2; placement[FNR-1]=$3; next }
            FNR==1 { next }
            {
                row=$5
                axis=($2==0 ? wrap[row] : ($2==1 ? "first-role" : ($2==2 ? "home-ending" : "job-ending")))
                key=axis FS family[row] FS placement[row]
                count[key]++; win[key]+=($15=="double_win")
                tie[key]+=($15=="abstains"); unavailable[key]+=($15=="unobserved")
            }
            END {for (key in count) print arm,cohort,key,count[key],win[key],tie[key],unavailable[key]}
        ' "$out/metadata.tsv" "$fit/$arm/pairs-$split.tsv"
    done
done | LC_ALL=C sort > "$out/strata.tsv"
awk -F '\t' -v OFS='\t' '{
    key=$1 FS $2 FS $3 FS $5; n[key]+=$6; win[key]+=$7; tie[key]+=$8; unavailable[key]+=$9
} END {for (key in n) print key,n[key],win[key],tie[key],unavailable[key]}' "$out/strata.tsv" |
    LC_ALL=C sort > "$out/placement.tsv"
(cd "$out" && sha256sum metadata.tsv strata.tsv placement.tsv > SHA256SUMS)

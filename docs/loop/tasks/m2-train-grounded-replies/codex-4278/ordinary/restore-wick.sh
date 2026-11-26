#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
r=$(realpath "${1:?Wick run}")
source "$r/panel-input/predecessor-paths.sh"
if [[ $# -ge 4 ]]; then codec=$(realpath "$4"); fi
check_hash "$codec_sha" "$codec"
models=$(realpath "${2:?nine models reconstructed from the pinned private packet}")
out=$(realpath -m "${3:?empty destination}")
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
panel="$r/panel-v3"
capture="$r/capture-learned-full-v1"
binary="$r/clients/v4/uor-chat"
(cd "$panel" && sha256sum -c --strict --quiet SHA256SUMS)
(cd "$capture" && sha256sum -c --strict --quiet SHA256SUMS)
(cd "$r/clients/v4" && sha256sum -c --strict --quiet SHA256SUMS)
mkdir "$out"
awk -F '\t' '!seen[$1]++ {print "dev\t"$0}' "$panel/dev/jobs.tsv" > "$out/cases.tsv"
awk -F '\t' 'NR==1 {print "natural\t"$0}' "$panel/natural/jobs.tsv" >> "$out/cases.tsv"
awk -F '\t' '{print "regress\t"$0}' "$panel/regress/jobs.tsv" >> "$out/cases.tsv"
test "$(wc -l < "$out/cases.tsv")" = 25
while IFS=$'\t' read -r cohort fold id; do
    original="$capture/learned/$cohort/trace/$id.json"
    model="$models/fold-$fold.d11"
    "$binary" --discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 \
        --script "$panel/$cohort/scripts/$id.json" --question-reader-trace > "$out/$id.json"
    cmp "$out/$id.json" "$original"
    printf '%s\t%s\t%s\t%s\n' "$cohort" "$fold" "$id" "$(sha256sum "$original" | cut -d' ' -f1)" >> "$out/identical.tsv"
done < "$out/cases.tsv"
(cd "$out" && sha256sum -- *.tsv *.json > SHA256SUMS)

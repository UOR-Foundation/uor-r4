#!/usr/bin/env bash
# Only previously sealed synthetic tensors and tables are used here.
set -euo pipefail
umask 077
unit=$(dirname "$(realpath "$0")")
out=$(realpath -m "${1:?fresh directory}")
base=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4380.f8bJahlc
data=$base/integer-finite
table=$base/integer-build/table
mkdir "$out"; cd "$out"
rustc --edition=2021 -Dwarnings -O "$unit/retention.rs" -o retention
"$table" pack "$data/joined.tsv" "$data/events.tsv" 90 baseline.bin
for artifact in "$data/shards-100000.bin" baseline.bin; do
    "$table" read "$artifact" 1 1 1540 | head -1 > "$(basename "$artifact").first"
done
for spec in "1 60000 shards-100000" "2 60000 baseline" "3 1 baseline" "4 50000 baseline"; do
    read -r row gold artifact <<< "$spec"
    read -r step order winner support < "$artifact.bin.first"
    printf '%d\t1\tA\t%d\t%d\t%d\t%d\t1540\n' "$row" "$gold" "$order" "$winner" "$support"
done > queries.tsv
./retention "$data/joined.cells" "$data/joined.counts" queries.tsv > results.tsv
tail -n +2 results.tsv | cut -f12 | cmp - <(printf '%s\n' both_correct lost_after_retention recovered_by_backoff wrong_with_and_without_retention)
awk -F '\t' 'BEGIN{OFS=FS}{$7++;print}' queries.tsv > stale.tsv
if ./retention "$data/joined.cells" "$data/joined.counts" stale.tsv > rejected.stdout 2> rejected.stderr; then exit 1; fi
grep -q 'serving disagrees' rejected.stderr

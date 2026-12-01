#!/usr/bin/env bash
# Authenticate the complete ordered shard list, then verify all bytes before GPU use.
set -euo pipefail
[[ $# == 3 ]]
cd "$1"
pin=$2
parents=$3
case $parents in 2) adaptations=2;; 256) adaptations=178;; *) exit 1;; esac
[[ "$pin" =~ ^[[:xdigit:]]{64}$ ]]
printf '%s  SHA256SUMS\n' "$pin" | sha256sum --strict --status -c -
sha256sum --strict --status -c SHA256SUMS
for meta in shards.tsv orders.tsv; do
    awk -v file="$meta" '$2==file{n++} END{exit n!=1}' SHA256SUMS
done
awk -F '\t' -v p="$parents" -v a="$adaptations" '
    NR==1 {if ($0!="name\tstratum\thistory_start\thistory_end\toriginal_rows\ttarget_rows") exit 1; next}
    NF!=6 || ($2!="parent" && $2!="adapt") || seen[$1]++ {bad=1; exit}
    $1 != sprintf("%s-%06d.bin",$2,num[$2]++) || $3 != last[$2]+0 || $4 <= $3 || $5 > 32768 || $6 > $5 || $6 < 1 {bad=1; exit}
    {last[$2]=$4}
    END {if (bad || last["parent"]!=p || last["adapt"]!=a) exit 1}
' shards.tsv
while IFS=$'\t' read -r name stratum lo hi rows targets; do
    [[ "$name" == name ]] && continue
    awk -v file="$name" '$2==file{n++} END{exit n!=1}' SHA256SUMS
    [[ $(stat -c%s "$name") == $((rows*4)) ]]
done < shards.tsv

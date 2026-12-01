#!/usr/bin/env bash
set -euo pipefail
umask 077
unit=$(dirname "$(realpath "$0")")
data=$(realpath "$1"); pin=$2; out=$3
mkdir "$out"
bash "$unit/inventory.sh" "$data" "$pin" 2
for defect in removed doubled changed; do
    cp -R "$data" "$out/$defect"
    dir="$out/$defect"
    case "$defect" in
        removed) rm "$dir/parent-000000.bin";;
        doubled) tail -1 "$dir/shards.tsv" >> "$dir/extra"; cat "$dir/extra" >> "$dir/shards.tsv";;
        changed) printf '\017' | dd of="$dir/parent-000000.bin" bs=1 seek=2 conv=notrunc status=none;;
    esac
    if bash "$unit/inventory.sh" "$dir" "$pin" 2 > "$dir/result.log" 2>&1; then exit 1; fi
    printf '%s\trefused\n' "$defect"
done

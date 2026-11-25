#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?experiment root}")
prior=$(realpath "${2:?frozen predecessor}")
device=$(realpath "${3:?new fitted tables}")
out=$(realpath -m "${4:?unused readback directory}")
recipe=$(realpath "$(dirname "$0")")
test "$(hostname -s)" = wick
mkdir "$out"
test "$(findmnt -no FSTYPE --target "$out")" = zfs
rustc --edition=2021 -O "$recipe/audit-winners.rs" -o "$out/audit-winners"
"$out/audit-winners" "$prior/physical-wick-v1/matched/pair.bin" "$run/panel/groups.tsv" "$prior/physical-wick-v1/fit/joint/origins.tsv" "$device" > "$out/portable.json"
jq -Rn '[inputs|split("\t")] | .[0] as $keys | .[1:] | map(. as $values| [range($keys|length) as $i|{key:$keys[$i],value:($values[$i]|(tonumber? // .))}]|from_entries)' \
    < "$device/metrics.tsv" | jq -e -f "$recipe/summarize-fit.jq" > "$out/summary.json"
mkdir "$out/tampered"
ln "$device/fit-objectives.tsv" "$device/oracle-objectives.tsv" "$out/tampered/"
awk 'BEGIN{FS=OFS="\t"} NR==2 {$7++} {print}' "$device/metrics.tsv" > "$out/tampered/metrics.tsv"
if "$out/audit-winners" "$prior/physical-wick-v1/matched/pair.bin" "$run/panel/groups.tsv" "$prior/physical-wick-v1/fit/joint/origins.tsv" "$out/tampered" > "$out/tamper.stdout" 2> "$out/tamper.stderr"; then
    echo 'tampered raw quartet success count accepted' >&2; exit 1
fi
grep -q 'disagree' "$out/tamper.stderr"
(cd "$out" && sha256sum summary.json portable.json tamper.stderr > SHA256SUMS)

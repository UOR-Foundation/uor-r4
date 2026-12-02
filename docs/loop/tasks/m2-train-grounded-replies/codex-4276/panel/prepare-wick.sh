#!/usr/bin/env bash
set -euo pipefail
prior=$(realpath "${1:?sealed joint run}")
out=$(realpath -m "${2:?new quartet panel directory}")
recipe=$(realpath "$(dirname "$0")")
test "$(hostname -s)" = wick
mkdir "$out"
test "$(findmnt -no FSTYPE --target "$out")" = zfs
train="$prior/panel/train-v1"
physical="$prior/physical-wick-v1"
printf '%s  %s\n' ca7f77aca2e557117c0d370984ec88d514ea4555420ce198dcfa1cf940c8fd4d "$train/SHA256SUMS" |
    sha256sum --strict --quiet -c -
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$physical" && sha256sum --strict --quiet -c "$prior/primary-readback-v1/matched-fit.sha256")
(cd "$prior/audit-structural-query-sets-v1" && sha256sum --strict --quiet -c SHA256SUMS)
jq -ce --slurpfile order "$physical/matched/order.json" -f "$recipe/groups.jq" "$train/reference.json" > "$out/quartets.json"
jq -r '.[] | [.family,(if .wrapper=="quoted" then 0 else 1 end),.ordinals[]] | @tsv' "$out/quartets.json" > "$out/groups.tsv"
awk -F '\t' '{print "0\t"$3"\t"$4;print "0\t"$5"\t"$6}' "$out/groups.tsv" | LC_ALL=C sort > "$out/reconstructed-pairs.tsv"
awk -F '\t' '$1==0' "$physical/matched/pairs.tsv" | LC_ALL=C sort | cmp - "$out/reconstructed-pairs.tsv"
jq '.[0].admission = "defer"' "$train/reference.json" |
    if jq -ce --slurpfile order "$physical/matched/order.json" -f "$recipe/groups.jq" > /dev/null 2>"$out/rejected-control.txt"; then
        echo "mutated like-labelled pair accepted" >&2; exit 1
    else
        grep -q 'mismatched quartet labels' "$out/rejected-control.txt"
    fi
awk -F '\t' 'NR>1 && $1==0 {n+=$4; a+=$5; if ($2=="negated" && $3=="after") b=$5} END {if(n!=2048 || a!=64 || b!=64) exit 1; print n,a,b}' "$prior/audit-structural-query-sets-v1/counts.tsv" > "$out/window-identity.txt"
(cd "$out" && sha256sum groups.tsv quartets.json reconstructed-pairs.tsv rejected-control.txt window-identity.txt > SHA256SUMS)

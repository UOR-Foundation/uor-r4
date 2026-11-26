#!/usr/bin/env bash
# Seal closed evidence on Wick without copying Rust object caches or storing a second set of weights on the Hub.
set -euo pipefail
test "$(hostname -s)" = wick
r=$(realpath "${1:?completed study root}")
dst=$(realpath -m "${2:?new sibling ZFS archive}")
prior=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
test "$r" = /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
[[ $dst == "$r"-archive* && ! -e $dst ]]
test "$(findmnt -no FSTYPE --target "$r")" = zfs
test -f "$r/portable-restore-v1/receipt.json"
test -s "$r/portable-ordinary-v1/identical.tsv"
test -f "$r/ordinary-comparison-v1/SHA256SUMS"
(cd "$r/device-fit-v1" && sha256sum --strict --quiet -c GPU-FIT.sha256)
(cd "$r/models" && sha256sum --strict --quiet -c PACK.sha256)
for a in controls baseline candidate; do
    test -s "$r/capture-$a-v1/complete.utc"
    (cd "$r/grade-$a-v1" && sha256sum --strict --quiet -c SHA256SUMS)
done
# The previous archive supplies the signed D11, codec, exact baseline models, old panels and client.
test "$(sha256sum "$prior-archive/files.sha256" | cut -d' ' -f1)" = e63806322cbe04788280516bb82596c1c3d56068a2f7e4df9ae32d22637c6f3d
custody="$r/custody-final"
mkdir "$custody"
sha256sum "$prior-archive/files.sha256" "$r/fit-config-v1.sha256" "$r/panel-v2/SHA256SUMS" \
    "$r/models/PACK.sha256" "$r/portable-restore-v1/receipt.json" > "$custody/dependencies.sha256"
cd "$r"
# Each path is a regular closed file. Individual hard links preserve the measured
# bytes while avoiding directory links to trial code or existing build caches.
find . -type f ! -path './custody-final/paths.txt' \
    ! -path '*/target/*' ! -path './panel-target/*' ! -path '*/coverage-target/*' \
    ! -path './portable-restore-v1/download/*' ! -path './portable-restore-v1/restored/models/*' \
    ! -path './fixture-pack-check-*/identity/fold-*/ordered-all.d11' \
    -printf '%P\n' > "$custody/initial-list.txt"
{ cat "$custody/initial-list.txt"; find . -type f \( -name scope-margin-fixture -o -name within-prompt-scope-panel -o -name scope-coverage \) \
    -path '*/release/*' -printf '%P\n'; echo custody-final/paths.txt; } |
    LC_ALL=C sort -u > "$custody/paths.txt"
mkdir "$dst" "$dst/payload"
awk 'length==0 || /^\// || /(^|\/)\.\.(\/|$)/ {exit 1}' "$custody/paths.txt"
tr '\n' '\0' < "$custody/paths.txt" | xargs -0 -r cp --link --parents -t "$dst/payload" --
(cd "$dst/payload" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$dst/files.sha256"
sha256sum --strict --quiet -c "$dst/files.sha256"
(cd "$dst/payload" && sha256sum --strict --quiet -c "$dst/files.sha256")
jq -n --arg manifest "$(sha256sum "$dst/files.sha256" | cut -d' ' -f1)" \
    --argjson files "$(wc -l < "$dst/files.sha256")" \
    --argjson bytes "$(find "$dst/payload" -type f -printf '%s\n' | awk '{sum+=$1}END{printf "%.0f",sum}')" \
    '{verified_at_original_and_archive:true,files:$files,logical_bytes:$bytes,manifest_sha256:$manifest}' > "$dst/receipt.json"

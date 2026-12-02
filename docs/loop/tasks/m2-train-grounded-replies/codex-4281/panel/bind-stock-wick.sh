#!/usr/bin/env bash
set -euo pipefail
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
predecessor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$predecessor/panel-input/predecessor-paths.sh"
design="$study/panel-design-v1"
old="$predecessor/panel-v3"
capture=$(realpath "${1:?sealed stock capture}")
out=$(realpath -m "${2:?new bound-panel directory}")
on_wick
[[ $capture == "$study"/capture-stock-* && $out == "$study"/panel-v* && ! -e $out ]]
check_hash df5dbde00528c68738b1a12fecdddc2ad1000292fca2eb62bd4e1bfdcc1f74de "$design/SHA256SUMS"
check_hash 3aeb205388d3c62d7599f792d62c2532ef4b79d1751319519b86983337a23b3b "$old/SHA256SUMS"
(cd "$design" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$old" && awk '$2 ~ /^\.\/(dev|natural|regress)\// {print}' SHA256SUMS | sha256sum --strict --quiet -c -)
test "$(cat "$capture/stock/fresh/processes.ok")" = true
check_hash "$parent_sha" "$stock_model"
check_hash "$client_sha" "$client"
grep -Fqx "$parent_sha  $stock_model" "$capture/artifacts.sha256"
grep -Fqx "$client_sha  $client" "$capture/dispatch.sha256"
grep -Fqx "$(digest "$design/SHA256SUMS")  $design/SHA256SUMS" "$capture/dispatch.sha256"
binary="$study/panel-target/release/within-prompt-scope-panel"
grep -Fqx "$(digest "$binary")  $binary" "$design/authority.sha256"
mkdir "$out"
cp -al "$old/"{dev,natural,regress} "$out/"
jq -se . "$capture/stock/fresh/rows.jsonl" > "$out/fresh-stock.json"
"$binary" bind "$design/fresh/reference.json" "$out/fresh-stock.json" "$out/fresh"
cmp "$design/fresh/ids.txt" "$out/fresh/ids.txt"
cmp "$design/fresh/jobs.tsv" "$out/fresh/jobs.tsv"
diff -qr "$design/fresh/scripts" "$out/fresh/scripts"
jq -e --slurpfile designed "$design/fresh/reference.json" ' map(del(.stock))==$designed[0]' "$out/fresh/reference.json" >/dev/null
mkdir "$out/fresh/states/scope-swap"
while read -r id; do
    jq -ce '.affirmed as $original | .affirmed=.excluded | .excluded=$original' \
        "$out/fresh/states/correct/$id.json" > "$out/fresh/states/scope-swap/$id.json"
done < "$out/fresh/ids.txt"
sha256sum "$0" "$binary" "$design/SHA256SUMS" "$old/SHA256SUMS" "$capture/SHA256SUMS" > "$out/authority.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
sha256sum "$out/"{SHA256SUMS,fresh/reference.json}

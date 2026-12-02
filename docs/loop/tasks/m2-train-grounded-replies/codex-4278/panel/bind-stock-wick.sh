#!/usr/bin/env bash
set -euo pipefail
new=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$new/panel-input/predecessor-paths.sh"
source_panel=$(realpath "${1:?sealed design panel}")
capture=$(realpath "${2:?sealed natural stock capture}")
out=$(realpath -m "${3:?new stock-bound panel}")
on_wick
[[ $source_panel == "$new"/panel-v* && $capture == "$new"/capture-natural-stock-* &&
    $out == "$new"/panel-v* && ! -e $out ]]
(cd "$source_panel" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
test "$(cat "$capture/stock/natural/processes.ok")" = true
check_hash "$parent_sha" "$stock_model"
check_hash "$client_sha" "$client"
grep -Fqx "$parent_sha  $stock_model" "$capture/artifacts.sha256"
grep -Fqx "$client_sha  $client" "$capture/dispatch.sha256"
tool="$new/panel-target/release/bound-instruction-panel"
mkdir "$out"
cp -al "$source_panel/dev" "$source_panel/regress" "$out/"
jq -se . "$capture/stock/natural/rows.jsonl" > "$out/stock.json"
"$tool" bind-natural "$source_panel/natural/reference.json" "$out/stock.json" "$out/natural"
sha256sum "$0" "$tool" "$source_panel/SHA256SUMS" "$capture/SHA256SUMS" > "$out/authority.sha256"
cmp "$source_panel/natural/ids.txt" "$out/natural/ids.txt"
diff -qr "$source_panel/natural/scripts" "$out/natural/scripts"
jq -e --slurpfile designed "$source_panel/natural/reference.json" '    map(del(.stock))==$designed[0]' "$out/natural/reference.json" >/dev/null
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)

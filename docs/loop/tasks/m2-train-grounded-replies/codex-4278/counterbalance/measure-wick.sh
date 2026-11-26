#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
on_wick
original=$(realpath "${1:?sealed original natural panel}")
design=$(realpath "${2:?sealed complementary design}")
primary=$(realpath "${3:?completed primary learned capture}")
out=$(realpath -m "${4:?new complementary measurement record}")
recipe=$(realpath "${5:?reviewed ordinary capture and grade recipes}")
[[ $original == "$study"/panel-v* && $design == "$study"/panel-v*-complement-design &&
    $primary == "$study"/capture-learned-* && $recipe == "$study"/ordinary-recipe-* &&
    $out == "$study"/counterbalance-run-* && ! -e $out ]]
test -s "$primary/complete.utc"
test -s "$primary/SHA256SUMS"
primary_files=$(find "$primary" -type f ! -name SHA256SUMS | wc -l)
until [[ $(wc -l < "$primary/SHA256SUMS") == "$primary_files" ]]; do sleep 2; done
(cd "$primary" && sha256sum --strict --quiet -c SHA256SUMS)
test -s "$here/FIT.md"
(cd "$design" && sha256sum --strict --quiet -c SHA256SUMS)
sha256sum --strict --quiet -c "$design/authority.sha256"
(cd "$original" && sha256sum --strict --quiet -c SHA256SUMS)

client="$study/build/uor-chat-v4"
fitted="$study/fit-physical-v1/models"
learned="$fitted/fold-8/ordered-all.d11"
native="$root/relation-models-v1/matched/fold-8/ordered-all.d11"
tool="$study/build/counterbalance-target/release/bound-instruction-panel"
bound="$study/panel-v6-complement"
stock_capture="$study/capture-complement-stock-v1"
ordinary_capture="$study/capture-complement-ordinary-v1"
grade="$study/grade-complement-v1"
for path in "$bound" "$stock_capture" "$ordinary_capture" "$grade"; do test ! -e "$path"; done
mkdir "$out"
sha256sum "$0" "$here/"{PRE.md,FIT.md,factors.jq,control-census.jq} "$recipe/"*.sh "$recipe/"*.jq "$design/SHA256SUMS" "$primary/SHA256SUMS" > "$out/inputs.sha256"
references=(--slurpfile old "$original/natural/reference.json" --slurpfile new "$design/natural/reference.json")
jq -ne -L "$here" "${references[@]}" -f "$here/control-census.jq" > "$out/control-census.json"
date -u +%FT%T.%NZ > "$out/start.utc"
printf 'stock\tnatural\t%s\n' "$stock_model" > "$out/stock.tsv"
export UOR_BOUND_WORKERS=4
bash "$recipe/capture-wick.sh" "$client" "$design" "$out/stock.tsv" "$stock_capture"
test "$(cat "$stock_capture/stock/natural/processes.ok")" = true
(cd "$stock_capture" && sha256sum --strict --quiet -c SHA256SUMS)
jq -se . "$stock_capture/stock/natural/rows.jsonl" > "$out/stock.json"
mkdir "$bound"
"$tool" bind-natural "$design/natural/reference.json" "$out/stock.json" "$bound/natural"
cmp "$design/natural/ids.txt" "$bound/natural/ids.txt"
diff -qr "$design/natural/scripts" "$bound/natural/scripts"
jq -e --slurpfile old "$original/natural/reference.json" --slurpfile designed "$design/natural/reference.json" '
    INDEX($old[0][];.id) as $original |
    map(del(.stock))==$designed[0] and
    all(.[]; . as $new | $new.stock.earlier==$original[$new.complement_of].stock.earlier)
    ' "$bound/natural/reference.json" > "$out/identical-first-history.ok"
sha256sum "$design/SHA256SUMS" "$stock_capture/SHA256SUMS" "$tool" > "$bound/authority.sha256"
(
    cd "$bound"
    find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS
)
printf 'native\tnatural\t%s\ncorrect\tnatural\t%s\nlearned\tnatural\t%s\n' "$native" "$native" "$learned" > "$out/ordinary.tsv"
bash "$recipe/capture-wick.sh" "$client" "$bound" "$out/ordinary.tsv" "$ordinary_capture"
bash "$recipe/grade-wick.sh" "$bound" "$ordinary_capture" "$grade"
date -u +%FT%T.%NZ > "$out/complete.utc"
sha256sum "$bound/SHA256SUMS" "$stock_capture/SHA256SUMS" "$ordinary_capture/SHA256SUMS" "$grade/SHA256SUMS" > "$out/results.sha256"
(
    cd "$out"
    sha256sum ./* > SHA256SUMS.new
    mv SHA256SUMS.new SHA256SUMS
)

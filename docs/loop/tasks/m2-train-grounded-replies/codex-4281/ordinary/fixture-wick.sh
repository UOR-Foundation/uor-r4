#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
predecessor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$predecessor/panel-input/predecessor-paths.sh"
prior="$predecessor/ordinary-recipe-final-v1"
design="$study/panel-design-v1"
out=$(realpath -m "${1:?new fixture directory}")
on_wick
[[ $out == "$study"/ordinary-fixture-v* && ! -e $out ]]
check_hash df5dbde00528c68738b1a12fecdddc2ad1000292fca2eb62bd4e1bfdcc1f74de "$design/SHA256SUMS"
check_hash 52964f70ec639f8d77ea2cc8a3d24edd6bf1649dab2b13a80d8127dbc97c4288 "$prior/fixtures.jq"
check_hash 7b98ba6438c951edef3acc7938d8d47de3d8f008d0f2d4657d9e13dcd4174433 "$prior/raw.jq"
check_hash f98ff93e98a38873f747b0fa9df57f45ee93929ef7cb0caea69cb7e2c2311f98 "$prior/score.jq"
(cd "$design" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
# No reader process. Supply a synthetic history and cap solely to stress grading.
jq -ce '.[0:2] | map(.stock={earlier:{prompt:.first_prompt,ids:[1]},
  prompt:(.first_prompt+[1]+.second_suffix),stop:"max_tokens",ids:[range(48)|2]})' \
  "$design/fresh/reference.json" > "$out/synthetic-reference.json"
jq -ne -L "$prior" --slurpfile reference "$out/synthetic-reference.json" -f "$prior/fixtures.jq" \
  > "$out/source-eos-and-cap.json"
jq -n '[
 {id:"a",observed_scope:"defer",explicit_defer:true,original_defer_eos_exact:true},
 {id:"b",observed_scope:"stock_fallback",explicit_defer:false},
 {id:"c",observed_scope:"take",bound:{status:"take"},strict_take:true,
  first:{kind:"copy",first_wrong:{position:5,reason:"token"}}}
 ]|map(.+{arm:"baseline",cohort:"fresh",family:"fixture",genuine_history:true,
    expected_scope:"defer",stock_returned:{exact_through_eos:(.id!="c")}})' > "$out/synthetic-grades.json"
jq -se -f "$here/summary.jq" "$out/synthetic-grades.json" > "$out/grouped-grades.json"
jq -e '.[0].overall.defer | .explicit==1 and .false_take==1 and .stock_eos==2 and
  .fallback_stock_eos==1 and .explicit_stock_eos==1 and
  .first_attempt.first_wrong_positions==[{value:null,rows:2},{value:5,rows:1}]' \
  "$out/grouped-grades.json" > "$out/summary-check.json"
sha256sum "$0" "$here/"{grade,summary}.jq "$prior/"{fixtures,raw,score}.jq "$design/SHA256SUMS" > "$out/authority.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
sha256sum "$out/SHA256SUMS"

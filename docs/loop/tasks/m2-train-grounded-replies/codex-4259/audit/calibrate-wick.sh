#!/usr/bin/env bash
set -euo pipefail
umask 077

previous=$(realpath "${1:?sealed preceding Wick run}")
output=$(realpath -m "${2:?new calibration directory}")
recipe=$(realpath "$(dirname "$0")")
panel="$previous/panel/frozen"
mkdir "$output"

# Compare against the checkout-recorded manifests of both signed #4258 anchors.
(cd "$previous" && sha256sum --strict --quiet -c /dev/stdin) <<'MANIFEST'
03232fe9423772d178ccc3f1700b5682f340fc455adbb1d823d537a7373a62ac  anchor.ordinary/anchor.sha256
4cdaf9b7fbb431c7377029f177def0ada741f6b6627b875de9fe168cd61ecd71  anchor.correct/anchor.sha256
934688873af0c62404c4072e005b047e8495df58e70caf1beff8fe88e549831e  panel/frozen/freeze.sha256
MANIFEST
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
for anchor in ordinary correct; do
    (cd "$previous/anchor.$anchor" && sha256sum --strict --quiet -c anchor.sha256)
    for group in fresh regress historical; do
        input="$previous/anchor.$anchor/$group.raw"
        (cd "$input" && sha256sum --strict --quiet -c raw.sha256)
        jq -nce -L "$recipe" --arg group "spent-$group" --arg arm "$anchor" --argjson signed_checked true \
            --slurpfile references "$panel/$group/reference.json" \
            -f "$recipe/grade.jq" "$input"/{plain,trace,replay}/*.json > "$output/$anchor.$group.jsonl"
    done
done

jq -se '
  def census: {n:length, first:([.[]|select(.first.exact)]|length),
    returned:([.[]|select(.[.returned].exact)]|length), retries:([.[]|select(.retry!=null)]|length)};
  group_by([.arm,.cohort]) | map({arm:.[0].arm,cohort:.[0].cohort} + census) |
  if map([.arm,.cohort,.n,.first,.returned])==[
    ["correct","spent-fresh",128,32,32],["correct","spent-historical",4,4,4],["correct","spent-regress",16,16,16],
    ["ordinary","spent-fresh",128,0,0],["ordinary","spent-historical",4,4,0],["ordinary","spent-regress",16,16,16]]
  then . else error("signed predecessor EOS/attempt census changed") end
' "$output/"*.jsonl > "$output/signed-census.json"

first_id=$(head -1 "$panel/fresh/runtime-ids.txt")
jq -ne -L "$recipe" --slurpfile stock "$previous/anchor.ordinary/fresh.raw/trace/$first_id.json" \
    -f "$recipe/calibrate.jq" > "$output/damaged-fixtures.json"
for damaged in false true; do
    jq -sc --argjson damaged "$damaged" --slurpfile regress "$output/correct.regress.jsonl" \
        -f "$recipe/calibrate-summary.jq" "$output/correct.fresh.jsonl" | \
        jq -se -L "$recipe" -f "$recipe/summary.jq" | \
        jq -e --argjson damaged "$damaged" '{rows,failures:.no_op_failures|length} |
          select(.rows==1760 and .failures==(if $damaged then 1 else 0 end))' > "$output/synthetic-damaged-$damaged.json"
done
sha256sum "$panel/freeze.sha256" "$previous"/anchor.{ordinary,correct}/anchor.sha256 \
    "$recipe"/{raw.jq,events.jq,grade.jq,calibrate.jq,calibrate-summary.jq,summary.jq,calibrate-wick.sh} > "$output/input.sha256"
(cd "$output" && sha256sum input.sha256 signed-census.json damaged-fixtures.json \
    synthetic-damaged-{false,true}.json *.jsonl > calibration.sha256)

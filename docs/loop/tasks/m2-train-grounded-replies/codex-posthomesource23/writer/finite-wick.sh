#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed preceding writer root}")
old=$(dirname "$prior")
recipe=$(realpath "$(dirname "$0")")
artifact=$(awk 'NR==2 {print $2}' "$old/capture/frozen-inputs.sha256")
abstain=$(awk '$2 ~ /\/abstain.json$/ {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum -c --quiet executables.sha256)
(cd "$old/capture" && sha256sum -c --quiet CAPTURE.sha256 frozen-inputs.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
(cd "$old/recount" && sha256sum -c --quiet recount.sha256)
sha256sum "$old"/capture/{blind-writer-input.json,source-spans.json,reference-with-history.json} \
    "$old"/results/{native,gated,native-wrong}.json "$artifact" "$abstain" > inputs.sha256
jq --slurpfile refs "$old/capture/reference-with-history.json" '
  ($refs[0]|INDEX(.id)) as $r |
  map(.id as $id|.baseline.passes[0] as $p|$p.period_evidence as $e|
    {id:$id,stock:(if $e then $p.steps[$e.period_index+1].emitted else null end),stop:$r[$id].terminal_action}) |
  group_by(if .stock then [.stock] else [null,.stop] end) | map(sort_by(.id) | (first,last))' "$old/results/gated.json" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
for arm in native gated suffix-wrong-native suffix-wrong-gated suffix-unverified; do
    case "$arm" in
        native) mode=pending-assistant-span ;;
        gated) mode=period-gated ;;
        *) mode=$arm ;;
    esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-native.json "abstain-$arm.json"
    case "$arm" in
        native|gated) prior_mode=$mode; prior_raw=$arm ;;
        suffix-unverified) prior_mode=pending-assistant-span-rival; prior_raw=native-wrong ;;
        *) continue ;;
    esac
    run "$prior/target/release/direct-retry-writer" "$prior_mode" blind.json "predecessor-$arm"
    cmp "$arm.json" "predecessor-$arm.json"
    jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/$prior_raw.json" > "old-$arm.compact.json"
    jq -c . "$arm.json" | cmp - "old-$arm.compact.json"
done
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
jq -es --slurpfile refs "$old/capture/source-spans.json" --slurpfile gold "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
    native.json gated.json suffix-wrong-native.json suffix-wrong-gated.json suffix-unverified.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256

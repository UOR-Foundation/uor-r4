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
sha256sum "$old"/capture/{blind-writer-input.json,original-openers.json,source-spans.json,reference-with-history.json} \
    "$old/results/span.json" "$old/results/wrong.json" "$old/recount/span.jsonl" "$artifact" "$abstain" > inputs.sha256
jq -s --slurpfile refs "$old/capture/original-openers.json" '
  ($refs[0]|INDEX(.id)) as $r | group_by([.retry,.stop])
  | map(sort_by($r[.id].home_period_at,.id) | (first,last)) | map({id,stop,retry})' \
  "$old/recount/span.jsonl" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
for arm in native native-wrong job job-wrong gated gated-wrong gated-home-rival gated-value-rival gated-incomplete gated-stale gated-unrelated; do
    case "$arm" in
        native) mode=pending-assistant-span; prev=span ;;
        native-wrong) mode=pending-assistant-span-rival; prev=wrong ;;
        job-wrong) mode=period-job-rival ;;
        gated-wrong) mode=period-gated-rival ;;
        *) mode=period-$arm ;;
    esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-native.json "abstain-$arm.json"
    if [[ "$arm" == native || "$arm" == native-wrong ]]; then
        run "$prior/target/release/direct-retry-writer" "$mode" blind.json "predecessor-$arm"
        cmp "$arm.json" "predecessor-$arm.json"
        jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/$prev.json" > "old-$prev.compact.json"
        jq -c . "$arm.json" | cmp - "old-$prev.compact.json"
    fi
done
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
jq -es --slurpfile refs "$old/capture/source-spans.json" --slurpfile gold "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
    native.json native-wrong.json job.json job-wrong.json gated.json gated-wrong.json gated-home-rival.json \
    gated-value-rival.json gated-incomplete.json gated-stale.json gated-unrelated.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256

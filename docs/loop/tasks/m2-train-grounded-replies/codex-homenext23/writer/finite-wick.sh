#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed original job writer root}")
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
sha256sum "$old"/capture/{conditions.json,blind-writer-input.json,reference-with-history.json} \
    "$old/results/verified.json" "$old/recount/verified.jsonl" "$artifact" "$abstain" > inputs.sha256
jq -s 'group_by([.retry,.stop]) | map(.[:2][]) | map({id,stop,retry})' "$old/recount/verified.jsonl" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run "$prior/target/release/direct-retry-writer" pending-job-open-seed blind.json predecessor
for arm in native a b ab awrong bwrong bstale; do
    case "$arm" in
        native) mode=pending-job-open-seed ;;
        a) mode=pending-assistant-next ;;
        b) mode=pending-job-evidence ;;
        ab) mode=pending-assistant-next-job-evidence ;;
        awrong) mode=pending-assistant-next-rival ;;
        bwrong) mode=pending-job-evidence-rival ;;
        bstale) mode=pending-job-evidence-stale ;;
    esac
    exe="$writer/target/release/direct-retry-writer"
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-native.json "abstain-$arm.json"
done
cmp native.json predecessor.json
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/verified.json" > old.compact.json
jq -c . native.json | cmp - old.compact.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
jq -es --slurpfile refs "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
    native.json a.json b.json ab.json awrong.json bwrong.json bstale.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256

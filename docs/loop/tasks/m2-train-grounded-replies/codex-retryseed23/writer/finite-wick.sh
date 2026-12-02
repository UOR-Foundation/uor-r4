#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed homeseed writer root}")
recipe=$(realpath "$(dirname "$0")")
old=$(dirname "$prior")
candidate=$writer/target/release/direct-retry-writer
original=$prior/target/release/direct-retry-writer
artifact=$(awk 'NR==4 {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum -c --quiet executables.sha256)
(cd "$old/capture" && sha256sum -c --quiet CAPTURE.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
(cd "$old/recount" && sha256sum -c --quiet recount.sha256)
sha256sum "$old"/capture/{conditions.json,blind-writer-input.json} "$old/results/verified.json" \
    "$old/recount/verified.jsonl" "$artifact" "$prior/finite/abstain.json" > inputs.sha256
# Sample two old rows for every retry-state by stop/continue combination.
jq -s --slurpfile conditions "$old/capture/conditions.json" '
    ($conditions[0]|INDEX(.id)) as $c |
    group_by([.retry,.stop]) | map(.[:2][]) |
    map(. as $r | $c[.id] + {prior_retry:$r.retry,prior_exact:$r.passes[-1].exact})
' "$old/recount/verified.jsonl" > design.json
jq --slurpfile cases design.json '.rows |= map(select(.id as $id|any($cases[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run "$original" pending-home-relation-seed blind.json predecessor
for arm in native verified rival; do
    case $arm in
        native) mode=pending-home-relation-seed ;;
        verified) mode=pending-home-retry-seed ;;
        rival) mode=pending-home-retry-rival ;;
    esac
    run "$candidate" "$mode" blind.json "$arm"
    run "$candidate" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$candidate" "$mode" "$prior/finite/abstain.json" "abstain-$arm"
done
cmp native.json predecessor.json
cmp abstain-native.json abstain-verified.json
cmp abstain-native.json abstain-rival.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/verified.json" > old-raw.compact.json
jq -c . native.json | cmp - old-raw.compact.json
jq -es --slurpfile design design.json -f "$recipe/check-writer.jq" native.json verified.json rival.json > cases.json
(cd "$writer" && sha256sum -c --quiet executables.sha256)
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256

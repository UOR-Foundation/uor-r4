#!/usr/bin/env bash
set -euo pipefail
e=$(cd "$(dirname "$0")" && pwd)
base=$(realpath "$1")
out=$(realpath -m "$2")
mkdir -p "$out/capture" "$out/results"
cd "$out"
jq -ef "$e/fixture.jq" "$base" > fixture.json
jq 'map(.reference)' fixture.json > capture/reference-final.json
jq 'map(.span)' fixture.json > capture/source-spans.json
cp capture/reference-final.json capture/manifest.json
cd results
for mode in slot-bind pending-reader pending-force-true pending-force-false; do
 jq -c --arg m "$mode" 'map(.arms[$m])' ../fixture.json > "$mode.json"
done
sha256sum *.json > raw.sha256
sha256sum ../fixture.json > inputs.sha256
bash "$e/grade-wick.sh" "$out"
cd "$out/grade"
jq -e '[.overall[].returned.exact]==[10,13,16,0,8,8] and [.intent_pairs[].all_exact]==[2,6,8,0]' outcomes.json > truth.check
jq -e '.overall.reader_right==12 and .overall.reader_wrong==2 and .overall.abstain==2' recognition.json > decisions.check
jq -e '.attempts==16 and .disagreements==[]' reader-parity.json > parity.check
jq 'to_entries|.[0].value.attempts[0].prefix[0].incoming_cursor=123 | .[1].value.attempts[0].reader.consumption.index=-1|from_entries' prefix-pending-reader.json > corrupt.json
jq -esf "$e/reader-parity.jq" prefix-slot-bind.json corrupt.json prefix-pending-force-true.json prefix-pending-force-false.json |
 jq -e '(.disagreements|length)==2 and any(.disagreements[];.same_prefix==false) and any(.disagreements[];.receipt==false)' > faults.check
sha256sum *.check grade.sha256 > fixture.sha256

#!/usr/bin/env bash
set -euo pipefail
e=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "$2")
base=$(realpath "$1")
mkdir -p "$out/capture" "$out/results"
cd "$out"
jq -ecf "$e/fixture.jq" "$base" > fixture.json
jq 'map(.ref)' fixture.json > capture/reference-final.json
cp capture/reference-final.json capture/manifest.json
jq 'map(.span)' fixture.json > capture/source-spans.json
cd results
for arm in slot-bind pending-reader pending-scope pending-job-ref pending-scope-job pending-force-true pending-force-false; do
 jq -c --arg a "$arm" 'map(.arms[$a])' ../fixture.json > "$arm.json"
done
sha256sum ../fixture.json > inputs.sha256
sha256sum *.json > raw.sha256
bash "$e/grade-wick.sh" "$out"
cd "$out/grade"
jq -e '[.overall[].returned.exact]==[23,26,26,32,32,0] and [.overall[].returned.recognized]==[8,16,16,32,null,null]' outcomes.json > accuracy.check
jq -e '([.overall.known[].n]|sort)==[8,8,8,8] and (.overall.known|length)==4' effects.json > factorial.check
jq -s -e 'all(.[];.cases==32 and .disagreements==[])' pending-*-parity.json > parity.check
jq 'to_entries|.[0].value.attempts[0].prefix[0].incoming_cursor=-1|from_entries' prefix-pending-scope-job.json > broken-prefix
jq -esf "$e/reader-parity.jq" prefix-slot-bind.json broken-prefix prefix-pending-force-true.json prefix-pending-force-false.json|
 jq -e '(.disagreements|length)==1 and .disagreements[0].same_prefix==false' > corrupt.check
sha256sum *.check grade.sha256 > fixture.sha256

#!/usr/bin/env bash
set -euo pipefail
e=$(cd "$(dirname "$0")" && pwd)
base=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$out"
jq -ef "$e/fixture.jq" "$base" > fixture.json
jq 'map(.ref)' fixture.json > refs.json
jq 'map(.span)' fixture.json > spans.json
for arm in native force-true force-false; do
 jq -c --arg a "$arm" 'map(.arms[$a])' fixture.json > "$arm.raw"
 jq -ecf "$e/score.jq" --slurpfile refs refs.json --slurpfile spans spans.json "$arm.raw" > "$arm.scores"
 jq -ecf "$e/prefix.jq" "$arm.raw" > "$arm.prefix"
done
jq -escf "$e/join.jq" --slurpfile refs refs.json native.scores force-true.scores force-false.scores > paired.json
for report in outcomes movement wording; do jq -ef "$e/$report.jq" paired.json > "$report.json"; done
jq -e '[.overall[].returned.exact]==[5,8,0,4,4] and [.intent_pairs[].all_exact]==[1,4,0] and [.wording_groups[].all_exact]==[1,2,0]' outcomes.json > truth.check
jq -esf "$e/parity.jq" native.prefix force-true.prefix force-false.prefix > parity.json
jq -e 'all(.[];.physical_consumptions==8 and .disagreements==[])' parity.json > fixed.check
jq 'to_entries|.[0].value.attempts[0].prefix[0].incoming_cursor=99|from_entries' force-true.prefix > wrong-prefix.json
jq 'to_entries|.[0].value.attempts[0].intervention.consumption.consumed_bit=true|from_entries' force-false.prefix > wrong-consumption.json
jq -esf "$e/parity.jq" native.prefix wrong-prefix.json wrong-consumption.json |
 jq -e '.[0].disagreements[0].same_prefix==false and .[1].disagreements[0].correct_receipt==false' > negative.check
sha256sum *.check parity.json outcomes.json fixture.json > fixture.sha256

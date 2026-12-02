#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
dir=$(realpath "${1:?prepared grade controls}")
cd "$dir"
jq 'map(del(.role_pair,.admission_pair) |
    .routing.released.target=(if .completion=="stop" then 2 else 3 end))'     routed.grade.json > ending-correct.fixture.json
jq '
  map(if .completion=="stop" then
    .routing.released.target=3 |
    .first.ids[.first.decision.at]=617 |
    .first.stop="reader_exhausted" | .first.decision.chose="home" |
    .retry=true
  else . end)' ending-correct.fixture.json > ending-rescued.fixture.json
jq '
  map(if .completion=="stop" then .routing.released.target=0 else . end)
  ' ending-correct.fixture.json > ending-wrong-source-group.fixture.json

for kind in rescued wrong-source-group; do
    jq -en --arg arm_a correctly_routed --arg arm_b "$kind"       --slurpfile a ending-correct.fixture.json --slurpfile b "ending-$kind.fixture.json"       --argjson stock '[]' -f "$recipe/pair-readback.jq" > "ending-$kind.readback.json"
    jq -e '
      .all_members[0].strict_first_endings==2 and .all_members[1].strict_first_endings==1 and
      all(.all_members[];.issued==2 and .dispatched==2 and .original_releases==2 and .returned_exact==2) and
      (.paired_summary[0] |
        .a.strict_ending_flips==1 and .b.strict_ending_flips==0 and
        .a.returned_authenticated_ending_flips==1 and .b.returned_authenticated_ending_flips==1)
    ' "ending-$kind.readback.json" > "ending-$kind.check"
done

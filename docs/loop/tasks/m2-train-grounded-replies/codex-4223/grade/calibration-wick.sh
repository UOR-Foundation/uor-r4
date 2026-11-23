#!/usr/bin/env bash
set -euo pipefail

out=$(realpath "${1:?new calibration output}")
program=$(realpath "${2:?grader recipe}")
prior=$(realpath "${3:?sealed predecessor}")
mkdir "$out"
cd "$out"
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
jq -ce 'map({
  id,prompt,assistant,current_user,assistant_live:.auth_address,job:.sources.job,
  home:{declaration_start:.home_declaration.marker_start,value_start:.sources.home[0],value_end:.sources.home[1]},
  gold,copy_sources,terminal
})' "$prior/grade/packet.json" > packet.json
printf '[]\n' > empty.json
score() {
  jq -ec --slurpfile supplied "$1" --slurpfile literal "$2" --slurpfile relation "$2" \
    --slurpfile literal_negative empty.json --slurpfile relation_negative empty.json -f "$program" "$3"
}
score "$prior/results/supplied.json" "$prior/results/discovered.json" packet.json > joined.json
jq -ce 'length==720 and all(.[]; .same_source_complete_trace=={literal:true,relation:true} and
  .scores.supplied.first.physical_exact and .scores.literal.returned.physical_exact)' joined.json

id=$(jq -er '.[0].id' packet.json)
jq -c '.[0:1]' packet.json > one.json
for arm in supplied discovered; do
  jq -c --arg id "$id" '[.[]|select(.id==$id)]' "$prior/results/$arm.json" > "$arm.json"
done
jq '.[0].baseline.passes[0].steps[1].incoming_cursor=65535 | .[0].baseline.steps[1].incoming_cursor=65535' supplied.json > bad-cursor.json
jq '.[0].baseline.passes[0].reply[0]=1 | .[0].baseline.reply[0]=1 | .[0].baseline.passes[0].steps[0].emitted=1 | .[0].baseline.steps[0].emitted=1' supplied.json > bad-eos.json
jq '.[0].home_locator.status="missing" | .[0].home_locator.admitted_start=null |
    .[0].home_locator.candidate_count=0 | .[0].home_locator.source_verified=false |
    .[0].home_locator.candidate=null | .[0].home_locator.candidate_token=null' discovered.json > bad-abstention.json
for case in cursor eos; do
  if score "bad-$case.json" discovered.json one.json > "$case.stdout" 2> "$case.stderr"; then exit 1; fi
done
if score supplied.json bad-abstention.json one.json > abstention.stdout 2> abstention.stderr; then exit 1; fi
rg -o 'invalid token, physical read address or carried cursor' cursor.stderr
rg -o 'invalid emitted EOS, cap, exhaustion or retry mode' eos.stderr
rg -o 'bad returned attempt, retry or abstention' abstention.stderr

jq '.[0].copy_sources[3]=.[0].home.value_start' one.json > wrong-source-reference.json
score supplied.json discovered.json wrong-source-reference.json |
  jq -e '.[0].scores.supplied.returned | .literal_exact and (.physical_exact|not) and
    .physical_first_wrong.index==3 and .physical_first_wrong.expected_token==.physical_first_wrong.actual_token'

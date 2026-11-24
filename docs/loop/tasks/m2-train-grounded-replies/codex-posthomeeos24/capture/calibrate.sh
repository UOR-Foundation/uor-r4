#!/usr/bin/env bash
set -euo pipefail
umask 077
root=$(cd "$(dirname "$0")" && pwd)
mkdir "$root/calibration"
cd "$root/calibration"
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261124-codex-stmtrelease"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
readarray -t fixed < <(awk '{print $2}' "$prior/capture/frozen-inputs.sha256")
jq -n --slurpfile q "$root/requests.json" --slurpfile old "$prior/capture/release/manifest.json" '
    [$old[0][]|select(.conditions.order==0 and .conditions.family==0 and .pending=="home")]|.[0:4] as $examples |
    [$examples[] as $original | $q[0][] as $pattern | ["stop","job"][] as $state |
      {id:($original.id[0:8]+"-"+$pattern.family+"-"+$state), original:$original.id, family:$pattern.family,state:$state,
       script:{schema:"uor-r4.chat-script/1",turns:[{user:$original.turns[0]},
          {user:($original.context+" "+$pattern.common+$pattern[$state]+" "+$original.question)}]}}]
' > cases.json
mkdir scripts transcripts
jq -r '.[].id' cases.json | while IFS= read -r id; do
    jq --arg id "$id" '.[] | select(.id==$id) | .script' cases.json > "scripts/$id.json"
done
export STOCK="${fixed[0]}" ARTIFACT="${fixed[1]}" TOKENIZER="${fixed[2]}"
jq -r '.[].id' cases.json | xargs -P8 -I '{}' bash -c '
  "$STOCK" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48     --script "scripts/$1.json" > "transcripts/$1.json" 2> "transcripts/$1.stderr"
' stock '{}'
jq -n --slurpfile cases cases.json --slurpfile old "$prior/capture/release/spans.json" '
    ($old[0].rows | INDEX(.id)) as $spans |
    {rows:[$cases[0][]| . as $r | $spans[$r.original]|.id=$r.id]}' > spans.json
jq -n --slurpfile cases cases.json '{rows:[$cases[0][]|{id,pending:"home"}]}' > first-home.json
for file in transcripts/*.json; do
    id=${file#transcripts/}
    jq -ec --arg id "${id%.json}" '{id:$id,prompt:.turns[1].prompt_ids}|select(.prompt!=null)' "$file"
done | jq -s '{rows:.}' > blind.json
"$prior/release/target/release/statement-release" "$ARTIFACT" selected     blind.json spans.json first-home.json > prior-only.json
jq -n --slurpfile raw prior-only.json --slurpfile cases cases.json --slurpfile span spans.json '
    ($raw[0].rows|INDEX(.id)) as $raw |
    ($span[0].rows|INDEX(.id)) as $spans |
    [$cases[0][]| . as $case | $spans[.id] as $s | $raw[.id] as $r |
     {id,family,state,role:$r.role,
      both_periods: any($r.passes[];
          ([.steps[]|select(.release_armed)|.source] | .[0:2]) == [$s.job[1],$s.home[1]]),
      once_home_selected:any($r.passes[]; any(.release_receipts[]; .pending=="home" and .status=="selected"))}
    ]|group_by([.family,.state])|map({
       family:.[0].family,state:.[0].state,attempted:length,
       two_periods:map(select(.both_periods))|length,
       home_selected:map(select(.once_home_selected))|length
    })' > summary.json
sha256sum "$root/requests.json" cases.json spans.json first-home.json blind.json prior-only.json summary.json > calibration.sha256
cat summary.json

#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?Wick run}"); out=$(realpath -m "${2:?new calibration folder}")
mkdir "$out";cd "$out"
finite="$base/writer/finite"
cp "$finite"/{job-stock.json,job-candidate.json,job-ii.json,job-blind.json} .
jq '{key:"job",value:.}' job-stock.json > stock-map.json
jq '{key:"job",value:.}' job-candidate.json > client-map.json
jq '[{id:"job",turns:[.turns[].user]}]' job-stock.json > manifest.json
jq '{rows:[{id:"job",reached:true,first_prompt:.turns[0].prompt_ids,first_reply:.turns[0].reply_ids,first_stop:.turns[0].stop}]}' job-stock.json > reference.json
check(){
    jq -e --slurpfile c "$1" --slurpfile s stock-map.json --slurpfile ii job-ii.json --slurpfile b job-blind.json \
        --slurpfile manifest manifest.json -f "$base/grade/ordinary.jq" reference.json
}
check client-map.json > matched.json
jq -en --slurpfile m matched.json --slurpfile stock job-stock.json --slurpfile client job-candidate.json '
 $m[0][0].terminal=="abstained" and $stock[0].completed_turns==2 and $client[0].completed_turns==1' > ordinary.check
jq '.value.completed_turns=2' client-map.json > stale-completion.json
jq '.value.turns[0].reply_ids[0]+=1' client-map.json > altered-history.json
jq '.value.turns[1].prompt_ids[3]+=1' client-map.json > altered-prompt.json
jq '.value.turns[1].fact_binding.status="different"' client-map.json > altered-binding.json
for fixture in stale-completion altered-history altered-prompt altered-binding;do
    if check "$fixture.json" > /dev/null 2>"$fixture.stderr";then exit 1; fi
    echo "$fixture rejected" >> ordinary.check
done
sha256sum *.json *.stderr ordinary.check "$base/grade/ordinary.jq" "$base/independent/probe-ordinary.sh" > calibration.sha256

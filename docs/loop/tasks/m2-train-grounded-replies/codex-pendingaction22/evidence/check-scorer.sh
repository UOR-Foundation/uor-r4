#!/usr/bin/env bash
set -euo pipefail
e=$(cd "$(dirname "$0")" && pwd)
p=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$out"
jq -ef "$e/scorer-fixture.jq" --slurpfile refs "$p/capture/reference-final.json" --slurpfile spans "$p/capture/source-spans.json" "$p/results/relation-veto.json" > fixture.json
jq 'map(.reference)' fixture.json > refs.json
jq 'map(.spans)' fixture.json > spans.json
for arm in none job perfect bad-source bad-eos; do
 jq --arg mode "$arm" 'map(.arms[$mode])' fixture.json | jq -ef "$e/score.jq" --slurpfile refs refs.json --slurpfile spans spans.json > "$arm.json"
done
jq -esf "$e/join.jq" none.json none.json job.json perfect.json | jq -ef "$e/outcomes.jq" > outcomes.json
jq -e '[.overall[]|[.arm,.returned.exact]]==[["baseline",4],["none",4],["job",4],["correct",8],["swapped",0],["inferred",8]] and all([.order_pairs,.repeat_pairs,.terminal_pairs][]; all(.[]|select(.arm=="correct"); .both==4 and .distinct_exact==4))' outcomes.json > correct-and-swapped.check
jq -e 'length==8 and all(.[];.passes[0].exact and (.passes[0].exact_physical|not))' bad-source.json > missing-address.check
jq -e 'length==8 and all(.[];(.passes[0].exact|not) and .passes[0].wrong[1:]==[1,null])' bad-eos.json > missing-eos.check
sha256sum fixture.json outcomes.json *.check > fixture.sha256

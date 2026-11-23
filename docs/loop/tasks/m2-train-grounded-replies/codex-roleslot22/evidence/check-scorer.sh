#!/usr/bin/env bash
set -euo pipefail
e=$(cd "$(dirname "$0")" && pwd)
p=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$out"
jq -ef "$e/scorer-fixture.jq" --slurpfile refs "$p/capture/reference-final.json" --slurpfile spans "$p/capture/source-spans.json" "$p/results/pending-inferred.json" > fixture.json
jq 'map(.reference)' fixture.json > refs.json
jq 'map(.spans)' fixture.json > spans.json
for arm in first-mentioned perfect job home bad-source bad-eos; do
 jq --arg a "$arm" 'map(.arms[$a])' fixture.json|jq -ef "$e/score.jq" --slurpfile refs refs.json --slurpfile spans spans.json > "$arm.json"
done
jq -escf "$e/join.jq" first-mentioned.json perfect.json job.json home.json > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -e '[.overall[]|[.arm,.returned.exact]]==[["current",8],["bound",16],["correct",16],["swapped",0],["job",8],["home",8]] and [.mention_pairs[]|[.both_exact,.same_opener]]==[[0,0],[8,8],[8,8],[0,8],[4,8],[4,8]] and .order_pairs[1].both_exact==8' outcomes.json > pairing.check
jq -e 'all(.[];.passes[0].exact and (.passes[0].exact_physical|not))' bad-source.json > missing-address.check
jq -e 'all(.[];(.passes[0].exact|not) and .passes[0].wrong[1:]==[1,null])' bad-eos.json > missing-eos.check
sha256sum fixture.json outcomes.json *.check > fixture.sha256

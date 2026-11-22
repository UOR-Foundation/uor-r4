#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
scripts=$(cd "$(dirname "$0")" && pwd)
scorer="$scripts/grade.jq"
if [[ ! -f $scorer ]]; then scorer="$scripts/../../codex-nativepost22/evidence/grade.jq"; fi
mkdir "$out"
cd "$root/results"
sha256sum -c raw.sha256 inputs.sha256 > "$out/seals.check"
for arm in native disabled carry inverted nothing home carry-stop carry-home; do
  jq -ef "$scorer" --slurpfile gold "$root/capture/reference-final.json" "$arm.json" > "$out/$arm.json"
done
cd "$out"
jq -esf "$scripts/join.jq" {native,disabled,carry,inverted,nothing,home,carry-stop,carry-home}.json > paired.json
jq -ef "$scripts/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|{id,pair,ending,wording,intent,arms:[("native","disabled","carry","inverted","same_bank_correct","same_bank_swapped","correct","swapped") as $a|.[$a] as $p|
  {arm:$a,retried:(($p|length)>1),first_exact:$p[0].exact,returned_exact:$p[-1].exact,first_wrong:$p[0].first_wrong,
    returned_wrong:$p[-1].first_wrong,boundary:$p[-1].boundary,winner:$p[-1].selected.winner.form,token:$p[-1].at_token}]}' paired.json > rows.jsonl
sha256sum outcomes.json rows.jsonl > grade.sha256
jq -ef "$scripts/attribution.jq" --slurpfile gold "$root/capture/reference-final.json" \
  --slurpfile diff "$root/capture/user-intent-diff.json" "$root/results/carry.json" > attribution.json
jq -ef "$scripts/attribution-summary.jq" attribution.json > attribution-summary.json
sha256sum attribution-summary.json > attribution.sha256

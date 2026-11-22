#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
scorer="$recipes/grade.jq"
if [[ ! -f $scorer ]]; then scorer="$recipes/../../codex-nativepost22/evidence/grade.jq"; fi
mkdir "$out"
cd "$root/results"
sha256sum -c inputs.sha256 raw.sha256 > "$out/identities.check"
for arm in carry clause disabled carry-stop carry-home; do
  jq -ec -f "$scorer" --slurpfile gold "$root/capture/reference-final.json" "$arm.json" > "$out/emissions-$arm.json"
  jq -ecf "$recipes/votes.jq" "$arm.json" > "$out/votes-$arm.json"
  jq -ec --slurpfile v "$out/votes-$arm.json" '($v[0]|INDEX(.id)) as $m|map(. as $r|
     if (.passes|length)!=($m[.id].passes|length) then error("missing pass") else
     .passes|= [range(0;length) as $i|.[$i]+{vote:$m[$r.id].passes[$i]}] end)' "$out/emissions-$arm.json" > "$out/$arm.json"
done
cd "$out"
jq -escf "$recipes/join.jq" --slurpfile ann "$root/capture/clause-annotations.json" {carry,clause,disabled,carry-stop,carry-home}.json > paired.json
jq -ef "$recipes/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|{id,pair,intent,ending,wording,negated_home_pair:.annotation.negated_home_pair,
 arms:[("whole","clause","disabled","correct","swapped") as $a|.[$a] as $p|
 {arm:$a,retried:(($p|length)>1),first_exact:$p[0].exact,returned_exact:$p[-1].exact,first_wrong:$p[0].first_wrong,
 returned_wrong:$p[-1].first_wrong,index:$p[-1].boundary,winning_row:$p[-1].vote.winner,emitted:$p[-1].at_token,
 stop_votes:$p[-1].vote.stop,home_votes:$p[-1].vote.home,written:$p[-1].vote.written,consumed:$p[-1].vote.used}]}' paired.json > rows.jsonl
sha256sum outcomes.json rows.jsonl > grade.sha256
jq -ef "$recipes/range.jq" --slurpfile ann "$root/capture/clause-annotations.json" "$root/results/clause.json" > clause-range.json
sha256sum clause-range.json > range.sha256
jq -ef "$recipes/transitions.jq" paired.json > transitions.json
sha256sum transitions.json > transitions.sha256
for arm in carry clause; do
  jq -ecf "$recipes/hits.jq" --slurpfile ann "$root/capture/clause-annotations.json" "$root/results/$arm.json" > "hits-$arm.json"
done
jq -s 'def hist:group_by(.)|map({value:.[0],n:length});
 map({all:([.[].hits[]|[.vote,.location]]|hist),
   negated_home_stops:([.[]|select(.negated_home_stop)|.hits[]|[.vote,.location,.on_negator]]|hist),
   per_wording:(group_by([.wording,.intent])|map({wording:first.wording,intent:first.intent,
    hits:([.[].hits[]|[.vote,.location,.on_negator]]|hist)}))})|{whole:.[0],clause:.[1]}' hits-carry.json hits-clause.json > hit-locations.json
sha256sum hit-locations.json > hits.sha256
jq -ef "$recipes/contrasts.jq" paired.json > contrasts.json
sha256sum contrasts.json > contrasts.sha256

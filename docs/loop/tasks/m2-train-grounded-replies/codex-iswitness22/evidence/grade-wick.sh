#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
scorer="$recipes/value-score.jq"
if [[ ! -f $scorer ]]; then scorer="$recipes/../../codex-jobvalue22/evidence/score.jq"; fi
mkdir "$out"
cd "$run"
(cd results && sha256sum -c inputs.sha256 && sha256sum -c raw.sha256) > "$out/seals.txt"
for arm in baseline authenticated wrong; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$scorer" "results/$arm-$state.json" > "$out/base-$arm-$state.json"
    jq --slurpfile base "$out/base-$arm-$state.json" \
      -f "$recipes/retry.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==384 and (map(.id)|unique|length)==384 and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("unbalanced pairs") end' \
    "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
jq --slurpfile a "$out/authenticated.json" --slurpfile w "$out/wrong.json" '
 ($a[0]|INDEX(.id)) as $as|($w[0]|INDEX(.id)) as $ws|
 map({id,pair,intent,ending,wording,prompt_length,baseline:.passes,authenticated:$as[.id].passes,wrong:$ws[.id].passes})' \
 "$out/baseline.json" > "$out/paired.json"
jq -c '.[]|{id,pair,intent,ending,baseline_retries:((.baseline|length)-1),
 authenticated_retries:((.authenticated|length)-1),wrong_retries:((.wrong|length)-1),
 first_exact:.authenticated[0].exact,returned_exact:.authenticated[-1].exact,
 first_wrong:(.authenticated[0].first_wrong|if . then {index,expected,actual} else null end),
 returned_wrong:(.authenticated[-1].first_wrong|if . then {index,expected,actual} else null end),
 targets:.authenticated[0].targets,authenticated_witness:.authenticated[0].witness,wrong_witness:.wrong[0].witness,first_outstanding:.authenticated[0].first_unresolved}' "$out/paired.json" > "$out/paired.jsonl"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
tokenizer=$(awk '$2 ~ /\/tokenizer\.json$/ {print $2}' capture/frozen-inputs.sha256)
jq --slurpfile codec "$tokenizer" '
  ($codec[0].model.vocab|to_entries|INDEX(.value)) as $v|
  def token($id):{id:$id,piece:(if $id==null then null else $v[($id|tostring)].key end)};
  [.[]|. as $r|("first","returned") as $stage|
   .authenticated[(if $stage=="first" then 0 else -1 end)].first_wrong|select(.)|
   {ending:$r.ending,stage:$stage,index,expected:token(.expected),actual:token(.actual),action:.step.action}]|
  group_by(.)|map(.[0]+{rows:length})' "$out/paired.json" > "$out/wrong-tokens.json"
for item in nothing:stop home:continue; do
  state=${item%:*}
  intent=${item#*:}
  jq --arg intent "$intent" --slurpfile gold capture/reference-final.json \
    -f "$recipes/remaining.jq" "results/authenticated-$state.json" > "$out/obligations-$state.json"
done
jq -s 'add|group_by(.ending)|map({ending:.[0].ending,rows:length,
  remaining_per_row:([.[]|.events|length]|group_by(.)|map({count:.[0],rows:length})),
  by_action:([.[]|.id as $id|.events[]|{id:$id,form,entry,action,reason}]|
    group_by([.form,.entry,.action,.reason])|map(.[0]+{events:length,rows:(map(.id)|unique|length)}|del(.id)))})' \
 "$out/obligations-nothing.json" "$out/obligations-home.json" > "$out/remaining.json"

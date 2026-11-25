#!/usr/bin/env bash
set -euo pipefail
# Postprocess the completed TRAIN fit and saved device words without executing a model.
recipe=$(cd "$(dirname "$0")" && pwd)
root=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase
fit=$(realpath "${1:?completed FIT directory}")
out="$root/${2:?new diagnosis-* directory name}"
case "$fit" in "$root"/*) ;; *) exit 2 ;; esac
case "${2}" in diagnosis-*) ;; *) exit 2 ;; esac
test "$(dirname "$out")" = "$root"
train="$root/panel/train-v1/train/teacher.jsonl"
[[ $(sha256sum "$train" | cut -d' ' -f1) == "$(jq -er '.train_sha256' "$fit/fit-config.json")" ]]
[[ $(sha256sum "$fit/lofo.json" | cut -d' ' -f1) == "$(jq -er '.lofo_sha256' "$fit/fit-config.json")" ]]
[[ $(sha256sum "$fit/lofo-operational.json" | cut -d' ' -f1) == "$(jq -er '.lofo_operational_sha256' "$fit/fit-config.json")" ]]
folds=$(jq -er '.families|length' "$fit/lofo.json")
mkdir "$out"
for mode in whole phased; do
    inputs=()
    for ((f=0; f<folds; f++)); do
        folder="$fit/fold-$f-$mode"
        inputs+=("$folder/operational.json")
        jq --arg folder "$folder" --argjson fold "$f" '
          to_entries | map(.value + {fold:$fold,replay_index:.key,device_words:($folder+"/device.words")})' \
          "$folder/operational.json"
    done > "$out/$mode.jsonstream"
    sha256sum "${inputs[@]}" >> "$out/inputs.sha256"
done
sha256sum "$train" "$fit"/{fit-config,lofo,lofo-rows,lofo-operational,fit-words}.json "$fit/fit/device.words" >> "$out/inputs.sha256"
jq -en --slurpfile train "$train" --slurpfile fit "$fit/lofo-rows.json" \
    --slurpfile whole "$out/whole.jsonstream" --slurpfile phase "$out/phased.jsonstream" \
    -f "$recipe/fold-pairs.jq" > "$out/fold-pairs.json"
jq -en --slurpfile analysis "$out/fold-pairs.json" --slurpfile report "$fit/lofo.json" '
   all(["whole","phased"][];
      . as $m | $analysis[0] as $a | $report[0][$m] as $r |
      ($a.totals[$m].opening.correct//0) == $r.opening.total.correct and
      ($a.totals[$m].release.correct//0) == $r.remaining.total.correct and
      ($a.role_pairs[$m].patterns["both-correct"]//0) == $r.role_pairs.both_strict and
      ($a.release_pairs[$m].patterns["both-correct"]//0) == $r.horizon_pairs.both_strict)' > "$out/crosscheck.json"
jq -en --slurpfile trains "$train" --slurpfile fits "$fit/fit-words.json" --slurpfile report "$fit/lofo.json" '
  ($report[0].families+["all"]) as $families |
  ($fits[0]|length) as $n |
  if $n!=5*($families|length) then error("fit bank shape differs") else
  $fits[0] | to_entries |
  map(.key as $i | .value as $v |
      {fold:$families[($i/5|floor)],bank:["admission","whole","opening","home-release","job-release"][$i%5],
       width:$v.bank.width,correct:$v.correct,minimum_recall:$v.minimum_recall,
       prototypes:[$v.origins | to_entries[] | .key as $j | .value as [$r,$slot] |
          $trains[$r] as $t | {id:$t.id,family:$t.family,first:$t.first,remaining:$t.remaining,
                              kind:$t.kind,slot:$slot,target:$v.bank.prototypes[$j].target,
                              votes:$v.bank.prototypes[$j].votes}]})
  end' > "$out/prototypes.json"
sha256sum "$out"/{fold-pairs,crosscheck,prototypes}.json > "$out/diagnosis.sha256"
cat "$out/diagnosis.sha256"

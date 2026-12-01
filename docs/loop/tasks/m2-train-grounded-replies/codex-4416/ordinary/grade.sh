#!/usr/bin/env bash
# Host-only detached grading after all 72 ordinary processes have exited.
set -euo pipefail
umask 077
[[ $# == 5 ]] || exit 2
ordinary=$(realpath "$1"); capture_hash=$2; device=$(realpath "$3"); physical_hash=$4; observer=$(realpath "$5")
root=/mnt/plexpool/uor-r4-corpus/runs
packet=$root/codex-4416-ordinary-packet.aGuvvpLR
check_members() { (cd "$1" && printf '%s  members.sha256\n' "$2" | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256); }
check_members "$ordinary" "$capture_hash"
check_members "$device" "$physical_hash"
check_members "$packet" 537caa447f8ecbf7b686c797ff1aee06702297463c321aaa819301a843a85271
out=$(mktemp -d "$root/codex-4416-ordinary-grade.XXXXXXXX")
cd "$out"
while IFS= read -r row; do
  id=$(jq -er .case_id <<<"$row")
  split=$(jq -er .split <<<"$row")
  meta="$out/$id.meta.json"
  jq -c . <<<"$row" > "$meta"
  for arm in frozen zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
    phys=-
    head=frozen
    if [[ $arm != frozen ]]; then
      phys="$out/$arm-$id.physical.json"
      jq -sec --arg id "$id" 'map(select(.case_id==$id))|if length==1 then .[0] else error("case identity") end' "$device/cold-$arm-$split.jsonl" > "$phys"
      head=$(jq -er --arg a "$arm" '.heads[$a].sha256' "$ordinary/GO.json")
    fi
    "$observer" row "$meta" "$ordinary/$arm/$id.stdout.json" "$ordinary/frozen/$id.stdout.json" "$phys" "$head" >> "$arm.jsonl"
  done
done < "$packet/truth.jsonl"
jq -es --slurpfile z zero.jsonl 'length==12 and [.[].generated_ids]==[$z[].generated_ids] and [.[].stop]==[$z[].stop]' frozen.jsonl >/dev/null
for arm in frozen zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
  jq -s --arg a "$arm" --slurpfile b frozen.jsonl '
    ($b|INDEX(.case_id)) as $base |
    {arm:$a,rows:length,groups:(group_by(.split)|map({split:.[0].split,rows:length,supported:(map(select(.supported))|length),eos:(map(select(.stop=="eos"))|length),exact:(map(select(.exact_through_eos==true))|length),first_wrong:(map(select(.supported))|group_by(.first_wrong)|map({offset:.[0].first_wrong,rows:length})),compared_to_frozen:(map(select(.supported)|. as $r|($base[.case_id]) as $b |
         if .exact_through_eos==$b.exact_through_eos and .first_wrong==$b.first_wrong then "same"
         elif .exact_through_eos or (($b.exact_through_eos|not) and .first_wrong>$b.first_wrong) then "later" else "earlier" end)|group_by(.)|map({movement:.[0],rows:length})),
         both_supported_exact_pairs:(map(select(.supported))|group_by(.group_id)|map(select(length==2 and all(.[];.exact_through_eos)))|length)}))}' "$arm.jsonl"
done | jq -s . > summary.json
sha256sum *.json *.jsonl > members.sha256
printf '%s\n' "$out"
sha256sum members.sha256 summary.json

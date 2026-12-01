#!/usr/bin/env bash
# Interpret the first actual vocabulary choice differing from the reference in the sealed count run.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: first-divergence.sh COMPLETED-ATTRIBUTION FIT-DIR EVAL-DIR RETENTION-ELF NEW-OUTPUT' >&2; exit 64; }
attr=$(realpath -e "$1")
fit=$(realpath -e "$2")
eval_dir=$(realpath -e "$3")
reader=$(realpath -e "$4")
out=$(realpath -m "$5")
rows="$eval_dir/score/suffix/rows.jsonl"
(cd "$attr" && sha256sum --strict --status -c sources.sha256)
read_source() { awk -v member="$1" '$2==member {print $1; found++} END {if (found!=1) exit 1}' "$attr/sources.sha256"; }
[[ $(read_source "$rows") == "$(sha256sum "$rows" | cut -d' ' -f1)" ]]
[[ $(read_source "$fit/SEALED") == "$(sha256sum "$fit/SEALED" | cut -d' ' -f1)" ]]
[[ $(read_source "$reader") == "$(sha256sum "$reader" | cut -d' ' -f1)" ]]
(cd "$fit"
 printf '%s  members.sha256\n' "$(<SEALED)" | sha256sum --strict --status -c -
 awk '$2=="./global.cells" || $2=="./global.mass" {print; n++} END{if(n!=2) exit 1}' members.sha256 | sha256sum --strict --status -c -)
mkdir "$out"
cd "$out"
jq -Rnr --slurpfile scores "$rows" '
  INDEX($scores[]; .id) as $by_id |
  inputs | split("\t") as $query | $by_id[$query[0]] as $r |
  if $r.id == null or ($query[1]|tonumber) != $r.pair or $query[2] != $r.side then error("bad score join") else . end |
  [range(0; ([($r.expected|length),($r.emitted|length)]|min)) | select($r.expected[.] != $r.emitted[.])] | first as $k |
  if $k != $r.grade.first_wrong_index then error("incorrect first wrong index") else . end |
  select($k != null) |
  if $r.grade.emitted_id_at_first_wrong != $r.emitted[$k] or $r.grade.expected_id_at_first_wrong != $r.expected[$k] then error("wrong original ID") else . end |
  [$r.id,$r.pair,$r.side,$r.expected[$k],$r.effective_orders[$k],$r.emitted[$k],$r.winner_counts[$k],
   (($query[7]|split(",")) + ($r.emitted[:$k]|map(tostring)) | join(","))] | @tsv
' "$attr/queries.tsv" > queries.tsv
"$reader" "$fit/global.cells" "$fit/global.mass" queries.tsv > decisions.tsv
jq -Rn --slurpfile s "$rows" '
  INDEX($s[]; .id) as $by_id |
  [inputs | split("\t")][1:] | map(. as $d | $by_id[.[0]] as $r |
    {id:$r.id, offset:$r.grade.first_wrong_index, kind:$r.grade.first_wrong_kind,
     gold:(.[3]|tonumber), served:(.[5]|tonumber), class:.[11], order:(.[4]|tonumber), full_order:(.[7]|tonumber)}) |
  if length != ([$s[]|select(.grade.first_wrong_index!=null)]|length) then error("missing decisions") else . end |
  def counts(f): group_by(f)|map({key:(.[0]|f|tostring),value:length})|from_entries;
  {compared:length,exact:([$s[]|select(.grade.exact_through_eos)]|length),
   censored:([$s[]|select(.grade.censored)]|length),by_offset:counts(.offset),by_kind:counts(.kind),
   by_class:counts(.class),after_opening:(map(select(.offset>0))|counts(.class))}
' decisions.tsv > summary.json
sha256sum "$attr/sources.sha256" queries.tsv decisions.tsv summary.json > sources.sha256

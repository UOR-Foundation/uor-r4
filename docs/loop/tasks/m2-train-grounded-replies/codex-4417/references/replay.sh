#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
data=$runs/codex-4417-natural-qualified.sM1iN3Ie
natural=$runs/20261127-codex-natural-reciprocal
first=$runs/codex-4417-independent-replies.YDtcOOAQ/independent-ballot.jsonl
mixed=$runs/codex-4417-mixed-ballot.vrBForGv/ballot.jsonl
edited=$runs/codex-4417-edit-annotation.RZdO0zkK/edit-answers.jsonl
out=$(mktemp -d "$runs/codex-4417-references-replay.XXXXXXXX")
(cd "$data" && sha256sum --strict --status -c members.sha256)
sha256sum --strict --status -c <<SUM
5a620e708576b0fc53a6db3c879ed60caa57b57e14fdd19456ccc21c36164b28  $natural/qualified-v1/train-input.jsonl
839769b4f96cebc90158d1fdb4107917f7556b2f17e72f680b69a22ad5d238a4  $natural/custody-native-v2/native/train-truth.jsonl
c4360aadaf3d2ad55edca63fa66fec6d67a36e2078d5b0321f709ae8637f4db1  $first
6c0d09321475e6a547e6ab3ff94c57ef9aa9ebb13b3076cbb74a1b02a6f5e045  $mixed
d300b3033581f931ee5ef37e416ebffd990b4b0789ddc929381441b5320a99c1  $edited
SUM
jq -en --slurpfile prompts "$natural/qualified-v1/train-input.jsonl" --slurpfile truth "$natural/custody-native-v2/native/train-truth.jsonl" -f "$here/select.jq" > "$out/roster.json"
cmp "$out/roster.json" "$data/roster.json"
"$here/partition.sh" "$data" "$out/grouping"
jq -e --slurpfile pairs "$out/grouping/pairs.json" -f "$here/validate-split.jq" "$out/grouping/partition.json" > "$out/split-validation.json"
cmp "$out/grouping/partition.json" "$here/split.json"
jq -en --slurpfile roster "$out/roster.json" --slurpfile p "$data/proposed.json" --rawfile order "$data/permutation" --slurpfile second "$first" --slurpfile third "$mixed" --slurpfile split "$here/split.json" -f "$here/materialize.jq" > "$out/labeled.json"
cmp "$out/labeled.json" "$data/labeled.json"
jq -en --rawfile spec "$data/edit-spec.tsv" --slurpfile r "$out/roster.json" --slurpfile rows "$out/labeled.json" -f "$here/edits.jq" > "$out/edited.json"
cmp "$out/edited.json" "$data/edited.json"
jq -en --slurpfile rows "$out/edited.json" --slurpfile queue "$data/edit-blind.jsonl" --slurpfile ballot "$edited" '
  ($queue|INDEX(.text)) as $q|($ballot|INDEX(.ticket)) as $b
  | [$rows[0][]|. as $r|$b[$q[.messages[0].content].ticket] as $v|{case_id,split,pair,supported,agree:($v.supported==.supported),alternative:$v.response}]
  | if ($queue|length)==22 and ($ballot|length)==22 and length==22 and (map(.case_id)|unique|length)==22 and all(.[];.agree and (.alternative|length)>0) then . else error("edit adjudication failed") end' > "$out/edit-grade.json"
cmp "$out/edit-grade.json" "$data/edit-grade.json"
jq -nc --slurpfile data "$out/labeled.json" --slurpfile edits "$out/edited.json" '
  [$data[0][]|select(.split!="excluded")|del(.alternatives,.article)+{variant:"original"}],$edits[0]' |
  jq -sc 'add|sort_by(.case_id,.variant)' > "$out/admitted.json"
jq -c '.[]|select(.split=="fit")|{case_id,variant,messages,supported,reference}' "$out/admitted.json" > "$out/writer.fit.jsonl"
jq -c '.[]|select(.split=="internal")|{case_id,variant,messages}' "$out/admitted.json" > "$out/internal-packet-input.jsonl"
jq -c '.[]|select(.split=="internal")|{case_id,variant,supported,reference,pair}' "$out/admitted.json" > "$out/internal-detached-truth.jsonl"
for file in admitted.json writer.fit.jsonl internal-packet-input.jsonl internal-detached-truth.jsonl; do cmp "$out/$file" "$data/$file"; done
printf 'Reproduced literal input/target split and checks at %s\n' "$out"
final=$runs/codex-4417-invariant-final.zFTFSoGO
final_vote=$runs/codex-4417-invariant-final-adjudication.TW2iWt80/adjudication.jsonl
sha256sum --strict --status -c <<SUM
80baf9b592fe82eb6ba15c8668c06b7eaaac8dea56963a20bca6e4a8fbe3a567  $data/members.sha256
e7dc14792aa4e3c1ddcc899aba22404d624b6e896dda522391b4580d791bc565  $final/members.sha256
76acd11742f9cd087fed40814fbe07d1029835cdf95dcf75024f5c6b9e9694c2  $final_vote
SUM
(cd "$final" && sha256sum --strict --status -c members.sha256)
jq -es 'length==11 and (map(.id)|unique|length)==11 and all(.[];.both_adequate==true)' "$final_vote" >/dev/null
jq -en --slurpfile rows "$out/admitted.json" --rawfile terms "$final/common-qualified.tsv" -f "$here/common.jq" > "$out/writer.json"
cmp "$out/writer.json" "$final/writer.json"
jq -c '.[]|select(.split=="fit")|{case_id,variant,messages,reference,supported}' "$out/writer.json" > "$out/final-fit.jsonl"
jq -c '.[]|select(.split=="internal")|{case_id,variant,reference,supported,pair}' "$out/writer.json" > "$out/final-internal-truth.jsonl"
cmp "$out/final-fit.jsonl" "$final/writer.fit.jsonl"
cmp "$out/internal-packet-input.jsonl" "$final/writer.internal-input.jsonl"
cmp "$out/final-internal-truth.jsonl" "$final/writer.internal-truth.jsonl"
printf 'Reproduced final 36 fit and eight internal records and invariant adjudication.\n'

#!/usr/bin/env bash
set -euo pipefail

panel=$(realpath "${1:?Wick panel root}")
train=$(realpath "${2:?sealed matched TRAIN}")
dev=$(realpath "${3:?sealed ordinary Dev}")
out=$(realpath -m "${4:?new audit directory}")
case "$out" in "$panel/"*) ;; *) exit 2 ;; esac
runs=$(dirname "$(dirname "$panel")")
prior="$runs/20261125-codex-window-pair-ending/panel"
recipe=$(realpath "$(dirname "$0")")
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS provenance/INPUTS.sha256)
(cd "$dev" && sha256sum --strict --quiet -c SHA256SUMS TRAIN-RECEIPT.sha256)
mkdir "$out"
cd "$out"

jq -en --slurpfile old_train "$prior/train-v3/train/reference.json" \
    --slurpfile old_held "$prior/frozen-v2/held/reference.json" --argjson new_train '[]' \
    --slurpfile target "$train/reference.json" -f "$recipe/novelty.jq" > novelty.json
jq -e '.rows==4096 and .history_rows==1536 and .writing_pass' novelty.json

jq -s -e '
    length==4144 and (.[0:4096]|all(.[]; .sentinel==null)) and
    (.[4096:]|all(.[]; .sentinel==true)) and
    (group_by(.family_id)|length==8 and all(.[]; length==518)) and
    (.[0:4096] |group_by([.family_id,.placement,.wrapper,.admission,.requested_role,
                           .requested_horizon,.order])|length==512 and all(.[]; length==8))
' "$train/teacher.jsonl" > teacher-independently-checked.json

for fold in "$dev"/fold-*; do
    id=${fold##*-}
    (cd "$fold" && jq -en --slurpfile ref held/reference.json --rawfile ids held/runtime-ids.txt \
        --argjson i "$id" '
        $ref[0] as $r | ($r|length)==64 and
        ([$r[].id]==($ids|split("\n")[:-1])) and
        ($r|all(.[]; .family_id==$i and .fact==$i)) and
        ($r|group_by([.placement,.wrapper,.admission,.requested_role,.requested_horizon,.order])|
        all(.[];length==1))
    ') > "oof-fold-$id.json"
done

awk -F '\t' '
    NR==FNR {if (NF!=4 || $1!=NR-1) exit 1; split($0,a,"\t"); fam[$1]=a[2]; pos[$1]=a[3]; next}
    NF!=3 || !($2 in fam) || !($3 in fam) || $2==$3 ||
        fam[$2]!=fam[$3] || pos[$2]!=pos[$3] {exit 1}
    {n[$1]++}
    END {if(n[0]!=2048 || n[1]!=1024 || n[2]!=512 || n[3]!=512) exit 1}
' "$train/rows.tsv" "$train/pairs.tsv"
printf '%s\n' 'true' > paired-index-independently-checked.json
sha256sum ./*.json > SHA256SUMS
sha256sum --strict --quiet -c SHA256SUMS
jq '{rows,history_rows,writing_pass,values_pass,shared_values:(.value|length),
     shared_leading:(.leading|length)}' novelty.json
sha256sum SHA256SUMS

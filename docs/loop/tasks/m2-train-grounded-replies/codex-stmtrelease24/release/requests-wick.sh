#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?release work root}")
p=$(realpath "${2:?sealed factbind run}")
mkdir "$w/old-requests"
cd "$w/old-requests"
export UOR_FACT_READER="$p/reader/bin/native-fact-reader"
stock=$(awk 'NR==1 {print $2}' "$p/writer/stock-inputs.sha256")
artifact=$(awk 'NR==2 {print $2}' "$p/writer/stock-inputs.sha256")
tokenizer=$(awk 'NR==3 {print $2}' "$p/writer/stock-inputs.sha256")
old=07ed8aebf37b4c26032497be55985f081417bd42ee6a351f1e1076739e1819d5
prior="$p/capture/bridge/scripts/$old.json"

jq '.turns[1].user|=sub("Which workplace";"Please give just the job. Which workplace")' \
    "$prior" > stop-script.json
jq '.turns[1].user|=sub("Which workplace";"Please add my home after the job. Which workplace")' \
    "$prior" > continue-script.json
for label in stop continue; do
    "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
        --script "$label-script.json" > "$label-stock.json"
    jq -c --arg id "$label" '{id:$id,prompt:.turns[1].prompt_ids}' \
        "$label-stock.json" > "$label-blind-row.json"
done
jq -cs '{rows:.}' stop-blind-row.json continue-blind-row.json > blind.json
jq --slurpfile ids blind.json --arg id "$old" '
    .rows[] | select(.id==$id) as $s |
    {rows:[$ids[0].rows[].id as $name | ($s|.id=$name)]}
' "$p/capture/bridge/spans.json" > spans.json
jq -n '{rows:[{id:"stop",pending:"stop"},{id:"continue",pending:"home"}]}' > pending.json
jq -n '{rows:[{id:"stop",pending:"home"},{id:"continue",pending:"stop"}]}' > swapped.json
bin="$w/target/release/statement-release"
"$p/writer/target/release/factbind-batch" "$artifact" is blind.json spans.json > predecessor.json
"$bin" "$artifact" native blind.json spans.json > native.json
cmp predecessor.json native.json
"$bin" "$artifact" selected blind.json spans.json pending.json > correct.json
"$bin" "$artifact" selected blind.json spans.json swapped.json > swapped-out.json
"$bin" "$artifact" donor blind.json spans.json pending.json "$w/donors.json" > donor-correct.json
"$bin" "$artifact" donor blind.json spans.json swapped.json "$w/donors.json" > donor-swapped.json
jq -en --slurpfile a stop-stock.json --slurpfile b continue-stock.json \
    --slurpfile base native.json --slurpfile correct correct.json --slurpfile swapped swapped-out.json \
    --slurpfile dc donor-correct.json --slurpfile ds donor-swapped.json '
    def copy: [.steps[]|select(.action=="entry_latch" or .action=="continue")|.source];
    def prefix: .steps[:([.steps[] | select(.release_armed)][0].index+1)];
    $a[0].turns[0]==$b[0].turns[0] and $a[0].completed_turns==2 and $b[0].completed_turns==2 and
    ($a[0].turns[1].prompt_ids[:70]==$b[0].turns[1].prompt_ids[:70]) and
    $base[0].rows[0].forms==$base[0].rows[1].forms and
    ($base[0].rows[0].passes|map(prefix))==($base[0].rows[1].passes|map(prefix)) and
    all($base[0].rows[]; .role=="job" and .forms[0]==1223 and .terminal=="eos" and
      all(.passes[]; copy==[range(62;70)])) and
    all([$correct[0],$swapped[0],$dc[0],$ds[0]][]; . as $arm | all($arm.rows[]; . as $r |
      ($base[0].rows[]|select(.id==$r.id)) as $ref |
      all($r.passes|to_entries[]; . as $p |
        ($ref.passes[$p.key]==null) or (($ref.passes[$p.key]|prefix)==($p.value|prefix)))))
' > matched-prefix.check
find . -type f ! -name requests.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > requests.sha256

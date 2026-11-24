#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
out="${2:?new finite ordinary probe directory}"
prev="$(dirname "$r")/20261124-codex-factbind"
c="$prev/capture/bridge"
batch="$prev/writer/target/release/factbind-batch"
client="$prev/writer/target/release/uor-chat"
d11=$(awk 'NR==2{print $2}' "$r/capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3{print $2}' "$r/capture/frozen-inputs.sha256")
umask 077
mkdir "$out"
cd "$out"
jq '[.rows|group_by([.role,.answerable])[]|first|.id]|sort' "$c/reference.json" > ids.json
jq --slurpfile ids ids.json '{rows:[.rows[]|select(.id as $id|$ids[0]|index($id)!=null)]}'     "$c/reference.json" > reference.json
jq --slurpfile ids ids.json '{rows:[.rows[]|select(.id as $id|$ids[0]|index($id)!=null)]}'     "$c/blind.json" > blind.json
jq --slurpfile ids ids.json '[.[]|select(.id as $id|$ids[0]|index($id)!=null)]'     "$c/manifest.json" > manifest.json
mkdir stock
mapfile -t ids < <(jq -r '.[]' ids.json)
test "${#ids[@]}" = 4
for id in "${ids[@]}"; do
    cp "$c/transcripts/$id.json" "stock/$id.json"
done
jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' stock/*.json > stock-index.jsonl
for arm in baseline candidate; do
    case "$arm" in
    baseline) export UOR_FACT_READER="$prev/reader/bin/native-fact-reader";;
    candidate) export UOR_FACT_READER="$r/statement/bin/native-statement-reader";;
    esac
    "$batch" "$d11" ii blind.json > "$arm.batch.json"
    mkdir "$arm"
    for id in "${ids[@]}"; do
        "$client" --discrete "$d11" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 --script /dev/stdin \
            < "$c/scripts/$id.json" > "$arm/$id.json"
    done
    jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' "$arm/"*.json > "$arm-index.jsonl"
    jq -ce --slurpfile c "$arm-index.jsonl" --slurpfile s stock-index.jsonl --slurpfile ii "$arm.batch.json" \
        --slurpfile b blind.json --slurpfile manifest manifest.json -f "$r/grade/ordinary.jq" reference.json > "$arm.check.json"
done
jq -ne --slurpfile a baseline.check.json --slurpfile b candidate.check.json '
    ($a[0]|length)==4 and ($b[0]|length)==4 and all([$a[0][], $b[0][]][]; .reached)' > ordinary.check
find . -type f ! -name probe-ordinary.sha256 -print0 | sort -z | xargs -0 sha256sum > probe-ordinary.sha256

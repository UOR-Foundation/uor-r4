#!/usr/bin/env bash
# Grade sealed physical rows, attaching stock from the matching checkpoint.
set -euo pipefail
umask 077
packet=${1:?intake root}
physical=${2:?sealed physical directory}
stock=${3:?matched-human-weights run root}
out=${4:?new grading directory}
here=$(cd "$(dirname "$0")" && pwd)
test -s "$physical/COMPLETE"
(cd "$physical" && sha256sum -c --status members.sha256)
mkdir "$out"
for endpoint in zero paired; do
    if [[ $endpoint == zero ]]; then
        model=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
        stock_rows=7ef837c8a977925b276aaa0232ba446b83b67c3d34a6f9e229c2d31f722c680e
    else
        model=1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e
        stock_rows=bf6d1fd00487726cf99574f2571cac410ef6351f2b4d5fa54c5ea3483e776eeb
    fi
    directory="$stock/$endpoint/received/verified/matched-human-weights/eval"
    jq -e --arg m "$model" --arg s "$stock_rows" '.artifact_sha256==$m and .rows_sha256==$s' "$directory/report.json" >/dev/null
    jq -e --arg m "$model" --arg p "$packet/output/pairs.jsonl" '
      .artifact_sha256==$m and .pairs==$p and .cap==1 and .eos==[1,1] and
      .gpu_cc==[8,9] and .cubin_sha256=="8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713"
    ' "$physical/$endpoint.device.json" >/dev/null
    rows_digest=$(awk -v name="$endpoint.rows.jsonl" '$2 == name {print $1}' "$physical/members.sha256")
    "$here/physical-grader/grade.sh" "$packet" "$physical/$endpoint.rows.jsonl" "$rows_digest" \
        "$directory/rows.jsonl" "$stock_rows" > "$out/$endpoint.json"
    jq 'del(.verdicts)' "$out/$endpoint.json" > "$out/$endpoint-summary.json"
done
(cd "$out" && sha256sum *.json > members.sha256 && sha256sum -c --status members.sha256)

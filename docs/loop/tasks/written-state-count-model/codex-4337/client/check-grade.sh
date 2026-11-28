#!/usr/bin/env bash
set -euo pipefail
umask 077
grading=$(realpath "${1:?grading source directory}")
gold=$(realpath "${2:?gold}")
truth=$(realpath "${3:?truth}")
records=$(realpath "${4:?actual fitted native records}")
out=$(realpath -m "${5:?fresh negative-control root}")
mkdir "$out"

reject() {
    local name=$1 filter=$2 diagnostic=$3
    jq -sce "$filter | .[]" "$records" > "$out/$name.jsonl"
    if bash "$grading/grade.sh" "$gold" "$truth" "$out/$name.jsonl" geometry.actual.native \
            "$out/$name-grade" > "$out/$name.log" 2>&1; then
        echo "accepted defective control $name" >&2
        return 1
    fi
    grep -Fq "$diagnostic" "$out/$name.log"
}

reject wrong-prefix '.[0].client.native_occurrence_steps[0].previous_id += 1' 'committed prefix identity'
reject false-eos 'first(to_entries[]|select(.value.client.stop!="eos")|.key) as $i |
    .[$i].client.stop="eos"' 'invalid EOS stream'
reject outside-source 'first(to_entries[]|.key as $row|.value.client.native_interval.steps|to_entries[] |
    select(.value.commit=="copy")|[$row,.key]) as [$row,$step] |
    .[$row].client.native_interval.steps[$step].source_pos=(.[$row].client.prompt_ids|length)' \
    'invalid copy address'
jq -sc 'first(to_entries[]|select(.value.swapped_case_id!=null)|.key) as $i |
    .[$i].swapped_case_id=.[$i].case_id | .[]' "$gold" > "$out/unmatched-gold.jsonl"
if bash "$grading/grade.sh" "$out/unmatched-gold.jsonl" "$truth" "$records" geometry.actual.native \
        "$out/unmatched-grade" > "$out/unmatched.log" 2>&1; then exit 1; fi
grep -Fq 'unmatched reciprocal case pairing' "$out/unmatched.log"
(cd "$out" && sha256sum *.log > REJECTIONS.sha256)

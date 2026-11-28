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
    local name=$1 filter=$2 diagnostic=$3 arm=${4:-geometry.actual.native}
    jq -sce "$filter | .[]" "$records" > "$out/$name.jsonl"
    if bash "$grading/grade.sh" "$gold" "$truth" "$out/$name.jsonl" "$arm" \
            "$out/$name-grade" > "$out/$name.log" 2>&1; then
        echo "accepted defective control $name" >&2
        return 1
    fi
    grep -Fq "$diagnostic" "$out/$name.log"
}

at_copy='first(to_entries[]|.key as $row|.value.client.native_interval.steps|to_entries[] |
    select(.value.commit=="copy")|[$row,.key]) as [$row,$step]'
at_release='first(to_entries[]|.key as $row|.value.client.native_interval.steps|to_entries[] |
    select(.value.event=="verified_end" and .value.ordinary_id!=1)|[$row,.key]) as [$row,$step]'
# Preserve the previous-ID chain and every reported final commit. The writer
# proposal must still attest to an ordinary EOS on the same release step.
eos_stream='
    .stop="eos" |
    .generated_ids=(.generated_ids[:$step]+[1]) |
    .native_interval.steps=(.native_interval.steps[:$step+1]) |
    .native_occurrence_steps=(.native_occurrence_steps[:$step+1]) |
    .native_interval.steps[$step].committed_id=1 |
    .native_occurrence_steps[$step].committed_id=1'

reject wrong-prefix '.[0].client.native_occurrence_steps[0].previous_id += 1' 'committed prefix identity'
reject false-eos 'first(to_entries[]|select(.value.client.stop!="eos")|.key) as $i |
    .[$i].client.stop="eos"' 'invalid EOS stream'
reject outside-source "$at_copy"' |
    .[$row].client.native_interval.steps[$step].source_pos=(.[$row].client.prompt_ids|length)' \
    'invalid copy address'
reject forged-native-eos "$at_release | .[\$row].client |= ($eos_stream)" \
    'ordinary commit differs from writer proposal'
reject forged-ordinary-eos "$at_release | .[\$row].client |= ($eos_stream"' |
    .native_interval.steps[$step].ordinary_id=1)' 'span ordinary ID differs from writer proposal'
reject noread-with-copy "$at_copy"' |
    .[$row].client.native_interval |= (.selection.span=null | .steps[$step].cursor=0 | .steps[$step].start=0)' \
    'NoRead cannot authorize a span trace'
reject missing-selection "$at_copy"' | del(.[$row].client.native_interval.selection)' \
    'missing or conflicting interval selection'
reject missing-interval "$at_copy"' | del(.[$row].client.native_interval)' \
    'missing interval trace for declared decoder'
reject wrong-cursor "$at_copy"' | .[$row].client.native_interval.steps[$step].cursor+=1' \
    'invalid selected interval cursor or release'
reject early-forced-stop "$at_copy | [.[\$row] | .client |= ($eos_stream"' |
    .native_interval.supplied_stop=true | .native_interval.steps[$step] |=
    (.event="verified_end" | .action="stop" | .commit="supplied_stop" | .cursor=.end |
     .source_pos=null | .source_id=null))]' \
    'invalid selected interval cursor or release' geometry.actual.supplied-stop
reject unflagged-forced-stop "$at_release | [.[\$row] | .client |= ($eos_stream"' |
    .native_interval.steps[$step] |= (.action="stop" | .commit="supplied_stop"))]' \
    'interval stop flag does not match release control' geometry.actual.supplied-stop
jq -sc 'first(to_entries[]|select(.value.swapped_case_id!=null)|.key) as $i |
    .[$i].swapped_case_id=.[$i].case_id | .[]' "$gold" > "$out/unmatched-gold.jsonl"
if bash "$grading/grade.sh" "$out/unmatched-gold.jsonl" "$truth" "$records" geometry.actual.native \
        "$out/unmatched-grade" > "$out/unmatched.log" 2>&1; then exit 1; fi
grep -Fq 'unmatched reciprocal case pairing' "$out/unmatched.log"
(cd "$out" && sha256sum *.log > REJECTIONS.sha256)

#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
stage=$(realpath "$1")
root_words=$(realpath "$2")
roots_sha=$3
cd "$stage"
test "$(hostname -s)" = wick
test ! -e members.sha256
projected=$r/private-4419-transport-bound.sdsYnLCM
physical=$r/codex-4419-writer-cross-cold-gpu-wick-4wT218nx
fit=$r/codex-4418-writer-run-pod63229579-v6
runtime=$r/private-4418-source-writer-device-v6.b5dEyES9
p4=$r/20261126-antigravity-p4-qual-r2/artifacts/p4.d11
verify() { (cd "$1"; printf '%s  members.sha256\n' "$2" | sha256sum --strict --status -c -; sha256sum --strict --status -c members.sha256); }
verify "$physical" d675e43e5108de9f6d6cf61dfcecf5df8b838a78bb2c135726c88a51290149b9
verify "$projected" 2a4b943065f7e86a8e88329abd384620dc2f22343f01790f67b3849dd95200d0
verify "$fit" e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07
printf '%s  %s\n' e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776 "$p4" "$roots_sha" "$root_words" | sha256sum --strict --status -c -
dd if="$p4" of=step-norm.u32 iflag=skip_bytes,count_bytes bs=1M skip=544201 count=272 status=none
cp "$root_words" roots.u32
cp "$runtime/objects/source-writer.sm_89.cubin" lexical.cubin
cp "$runtime/docs/loop/tasks/written-state-count-model/codex-4353/runner/src/cuda_driver.rs" .
printf '%s  %s\n' a1f97b98a9e9824e42a4f36e5827b34368a1f66b760ccba2233c6aa5a9f8d0ff step-norm.u32 0234a439d36a91c0e3dd16c1438069b3ae1da8ff904ee266980c76327a5ea125 cuda_driver.rs 63cb9db2e9dbd65a030412945b0eee6303cc1aa27acda280516bd11e3a460536 lexical.cubin | sha256sum --strict --status -c -
jq -nrc --rawfile truth "$projected/truth.tsv" --slurpfile cap "$physical/gpu-generations.jsonl" --slurpfile teach "$fit/441600-masked-teacher.jsonl" '
    [$truth|split("\n")[]|select(length>0)|split("\t")] | sort_by(.[0])[] as $t |
    $t[0] as $id | ($t[4]|split(",")|map(tonumber)) as $target |
    ([$cap[]|select(.id==$id and .seed==441600 and .train_arm=="masked")]|if length!=1 then error("wrong physical count") else .[0].prefix_ids end) as $prompt |
    ([$teach[]|select(.turn_id==$id)]|sort_by(.step)) as $tape |
    if ($tape|length)!=($target|length) then error("wrong teacher count") else
    range(0;$target|length) as $j | $tape[$j] as $rec | ($prompt + $target[:$j]) as $p |
    if $rec.target!=$target[$j] or $rec.prefix_len!=($p|length) or $rec.evaluation.carry_code!=$rec.evaluation.applied_carry then error("invalid teacher prefix") else
    {id:$id,offset:$j,prefix:$p,carry:$rec.evaluation.carry_code,ordered:$rec.evaluation.ordered_states,target:$target[$j]} end end' > probe-rows.jsonl
test "$(wc -l < probe-rows.jsonl)" -eq 141
deps=$r/codex-4418-grading.nQsiDx9x/target/release/deps
export PROBE_CUBIN="$stage/lexical.cubin" LEXICAL_CUBIN_SHA=63cb9db2e9dbd65a030412945b0eee6303cc1aa27acda280516bd11e3a460536 SOURCE_ENTRY_CUBIN_SHA=813bf25bd0b453a4e7e7525130b3b99c1192cd444dbc949fdec65bbc8825aef2
rustc --edition 2021 -C opt-level=2 -A dead_code -L "dependency=$deps" --extern sha2="$(ls "$deps"/libsha2-*.rlib)" --extern hex="$(ls "$deps"/libhex-*.rlib)" --extern serde_json="$(ls "$deps"/libserde_json-*.rlib)" probe.rs -o probe
sha256sum probe.rs prepare.sh release.sh probe cuda_driver.rs step-norm.u32 roots.u32 lexical.cubin probe-rows.jsonl > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256

#!/usr/bin/env bash
# Run inside the Wick GPU lease using one sealed supplied-scope control trace.
set -euo pipefail
test "$(hostname -s)" = wick
capture=$(realpath "${1:?sealed control capture}")
donor=$(realpath "${2:?predecessor custody root}")
out=$(realpath -m "${3:?new fixture output}")
bridge="$donor/writer-v4/bound-writer-readback"
device="$donor/writer-v4/writer-device"
codec="$donor/custody-v1/signed/tokenizer.json"
model="$donor/fit-physical-v1/models/fold-8/ordered-all.d11"
sha() { sha256sum "$1" | cut -d' ' -f1; }
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
test "$(sha "$bridge")" = a49caff0b408fd37fc006ff7a509eeb33d2892aad0c59a0eba173d1f583c1612
test "$(sha "$device")" = c2159274270df7f3168d7af3abc1a27b3dbf38c35401b5d95b830203568cc5b6
test "$(sha "$codec")" = a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
export CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0
jq -nce 'first(inputs | select(.exit==0 and .record.turns[1].stop=="eos" and
    .record.turns[1].role_action_trace.bound_instruction.status=="take" and
    any(.record.turns[1].role_action_trace.steps[];.words[0]==2 and .words[4]<4294967294)))' \
    "$capture/correct/fresh/rows.jsonl" > "$out/original.jsonl"
copy=$(jq -er 'first(.record.turns[1].role_action_trace.steps|to_entries[]|select(.value.words[0]==2)|.key)' \
    "$out/original.jsonl")
jq -ce --argjson i "$copy" '.record.turns[1].role_action_trace.steps[$i] |= (.words[4] += 1 | .candidate.source += 1)' \
    "$out/original.jsonl" > "$out/wrong-source.jsonl"
jq -ce '.record.turns[1].reply_ids[-1] = 42 | .record.completed_turns = 1' \
    "$out/original.jsonl" > "$out/wrong-eos.jsonl"
replay() { "$bridge" "$model" "$codec" "$out/$1.jsonl" "$device" "$out/$1" > "$out/$1.log" 2>&1; }
replay original
jq -e '.cases==1 and .learned_writer_steps>0 and .verified_releases==1' "$out/original/receipt.json" >/dev/null
reject() {
    local result=0
    replay "$1" || result=$?
    test "$result" = 1
    grep -F "$2" "$out/$1.log" >/dev/null
    cmp "$out/original/request.bin" "$out/$1/request.bin"
    cmp "$out/original/device.bin" "$out/$1/device.bin"
}
reject wrong-source "CUDA writer diverged at emitted token $((copy+1))"
reject wrong-eos 'wrong returned length or EOS'
sha256sum "$capture/SHA256SUMS" "$model" "$bridge" "$device" "$codec" "$0" > "$out/inputs.sha256"
jq -n --arg id "$(jq -er .id "$out/original.jsonl")" --argjson at "$((copy+1))" \
    '{control_id:$id,first_copy_token:$at,accepted:1,rejected:["changed first source address with unchanged token","changed terminal EOS"],
      device_requests_and_results_byte_identical:true}' > "$out/summary.json"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)

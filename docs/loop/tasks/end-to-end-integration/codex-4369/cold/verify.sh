#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 7 ]] || {
    echo 'usage: verify.sh ORIGINAL_CLI TOKENIZER COLD_TOKENS CHECKPOINT_DIR GPU_READBACK GPU_READBACK_SHA NEW_COLD_DIR' >&2
    exit 2
}
cli=$1
tokenizer=$2
helper=$3
checkpoints=$4
readback=$5
readback_sha=$6
out=$7
here=$(cd "$(dirname "$0")" && pwd)
cli_sha=15d5856ebf19200021700f77166a4caa641896c5f54ef0dbec279e0cc70a77e2
tok_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
helper_sha=9a8788a23633ee87246f64399566edfc4801a8bcc80a292c8fd8b2b6423c93fb
prefix_sha=e7f8b69d59bf78904b3236f530e4bfab9826176bec9069f4e5cccf23534ed90d
zero=1cfd72048fab4a613d575bd5bb1eeb8be4bf1318ef37c2edfd2bb23534e4f1e8
active=03668ee3c50df38ff1875069e861e386753580dbdf80865ce719f7da748f259c
pin() {
    [[ $1 =~ ^[0-9a-f]{64}$ ]]
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c -
}
sha() { sha256sum "$1" | cut -d' ' -f1; }

pin "$cli_sha" "$cli"
pin "$tok_sha" "$tokenizer"
pin "$helper_sha" "$helper"
pin "$readback_sha" "$readback"
pin "$zero" "$checkpoints/zero.uorbfy03"
pin "$active" "$checkpoints/active.uorbfy03"
pin a65feddb4fa415470235982a95034f098698ec793058ce6b9eef728ab8a367fa "$here/messages.json"
pin 40a49b30077e8a42b1ddb0b05ecacc93792bb2463033d290f9c02b4c9425ae81 "$here/prefix.json"
ids=$("$helper" "$tokenizer" prefix | jq -ce '.')
[[ "$ids" == "$(cat "$here/prefix.json")" ]]
[[ $(perl -ne 'print pack("v*", /\d+/g)' "$here/prefix.json" | sha256sum | cut -d' ' -f1) == "$prefix_sha" ]]
jq -e --argjson ids "$ids" --arg prefix "$prefix_sha" --arg zero "$zero" --arg active "$active" '
    .protocol == "uor-guarded-paired-opening-export-readback/1" and .verdict == "PASS"
    and .checkpoint_sha256 == [["zero.uorbfy03",$zero],["active.uorbfy03",$active]]
    and ([.ordinary_role_readback[].file] == ["zero.uorbfy03","active.uorbfy03"])
    and (.ordinary_role_readback | all(
        .prefix_ids == $ids and .prefix_u16le_sha256 == $prefix
        and .max_new_tokens == 1
        and .gpu_emitted_id == .emitted_id
        and (.gpu_emitted_id | type == "number" and floor == . and . >= 1 and . < 4096)
        and .checkpoint_sha256 == (if .file == "zero.uorbfy03" then $zero else $active end)))
' "$readback" >/dev/null

mkdir -m 700 "$out"
cp "$here/messages.json" "$out/messages.json"
cp "$here/prefix.json" "$out/prefix.json"
for arm in zero active; do
    checkpoint="$arm.uorbfy03"
    checkpoint_sha=$(sha "$checkpoints/$checkpoint")
    expected=$(jq -er --arg file "$checkpoint" '.ordinary_role_readback[] | select(.file == $file) | .gpu_emitted_id' "$readback")
    manifest=$out/$arm.manifest.json
    jq -cS -n --arg file_sha "$checkpoint_sha" --arg tok_sha "$tok_sha" '{
        schema:"uor-r4.butterfly-v3-chat/1", checkpoint_sha256:$file_sha, tokenizer_sha256:$tok_sha,
        dialogue_protocol:2, vocab_size:4096, bos_id:0, eos_id:1
    }' | tr -d '\n' > "$manifest"
    manifest_sha=$(sha "$manifest")
    case "$arm" in
        zero) pin ce53e0d4d4a55283b03ae116361f603e4f6a4068bb2e9a5a022e6ce3af66f294 "$manifest" ;;
        active) pin ddfefb62c4fe2567ccb4e31560aefe10154bebeea71c25ae93f82da22e67cb2a "$manifest" ;;
    esac

    "$cli" --butterfly-v3 "$manifest" "$manifest_sha" "$checkpoints/$checkpoint" "$tokenizer" \
        "$out/messages.json" 1 --trace "$out/$arm.trace.json" \
        > "$out/$arm.response.bytes" 2> "$out/$arm.stderr"
    "$helper" "$tokenizer" "decode:$expected" > "$out/$arm.expected.bytes"
    cmp "$out/$arm.response.bytes" "$out/$arm.expected.bytes"
    stop=cap
    if [[ $expected == 1 ]]; then stop=eos; fi
    jq -e --argjson ids "$ids" --arg digest "$prefix_sha" --argjson id "$expected" --arg stop "$stop" '
        .prefix == $ids and .prefix_u16le_sha256 == $digest and .emitted == [$id] and .stop == $stop
    ' "$out/$arm.trace.json" >/dev/null
    jq -n --arg arm "$arm" --arg checkpoint "$checkpoint_sha" --arg manifest "$manifest_sha" \
      --arg trace "$(sha "$out/$arm.trace.json")" --arg response "$(sha "$out/$arm.response.bytes")" \
      --argjson id "$expected" --arg stop "$stop" '{
        arm:$arm, checkpoint_sha256:$checkpoint, manifest_sha256:$manifest, trace_sha256:$trace,
        response_sha256:$response, emitted_id:$id, stop:$stop,
        prefix_ids_equal:true, emitted_id_equal:true, stop_equal:true, stdout_equal:true
    }' > "$out/$arm.parity.json"
done
jq -n --arg cli "$cli_sha" --arg tokenizer "$tok_sha" --arg helper "$helper_sha" \
  --arg gpu "$readback_sha" --arg prefix "$prefix_sha" --argjson ids "$ids" \
  --arg messages "$(sha "$out/messages.json")" --slurpfile zero "$out/zero.parity.json" \
  --slurpfile active "$out/active.parity.json" '{
    schema:"uor-guarded-paired-opening-ordinary-cold/1", verdict:"PASS", checked:2, max_new_tokens:1,
    cli_sha256:$cli, tokenizer_sha256:$tokenizer, helper_sha256:$helper, gpu_readback_sha256:$gpu,
    prefix_ids:$ids, prefix_u16le_sha256:$prefix, messages_sha256:$messages, arms:($zero+$active)
}' > "$out/report.json"
(
    cd "$out"
    find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --status -c members.sha256
)

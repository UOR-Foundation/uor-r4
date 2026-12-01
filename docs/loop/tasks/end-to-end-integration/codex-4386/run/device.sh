#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: device.sh INPUT_DIR GO_JSON GO_SHA256 GPU_UUID FRESH_OUT' >&2; exit 64; }
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
# shellcheck source=device-gate.sh
source "$here/device-gate.sh"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
go=$(realpath -e -- "$2")
uuid=$4
valid_uuid "$uuid"
[[ $3 =~ ^[a-f0-9]{64}$ && $(sha "$go") == "$3" ]]
jq -e --arg uuid "$uuid" --arg runner "$(sha "$0")" --arg gate "$(sha "$here/device-gate.sh")" \
    '.lab=="codex" and .unit==4386 and .decision=="v4-engineering-fixtures" and .gpu_uuid==$uuid
      and .runner_sha256==$runner and .gate_sha256==$gate' "$go" >/dev/null
out=$(realpath -m -- "$5")
[[ ! -e "$out" && ! -L "$out" ]]
if [[ $(hostname -s) == wick ]]; then
    exec 9<"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || exit 75
fi
device=$(device_gate "$(command -v nvidia-smi)" "$uuid") || { rc=$?; echo "device gate refused with exit $rc" >&2; exit "$rc"; }
inputs=$(realpath -e -- "$1")
client="$inputs/uor-chat"
replay="$inputs/v4-physical-replay"
verify="$inputs/v4-engineering-verify"
jq -e --arg client "$(sha "$client")" --arg replay "$(sha "$replay")" --arg verifier "$(sha "$verify")" \
    '.client_sha256==$client and .replay_sha256==$replay and .verifier_sha256==$verifier' "$go" >/dev/null
checkpoint="$inputs/checkpoint.uorbfy04"
tokenizer="$inputs/tokenizer.json"
manifest="$inputs/chat-manifest.json"
cubin="$inputs/butterfly_kernels_v4.sm_89.cubin"
manifest_sha=6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa
cubin_sha=1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5
[[ $(sha "$checkpoint") == 7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8 ]]
[[ $(sha "$tokenizer") == a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 ]]
[[ $(sha "$manifest") == "$manifest_sha" && $(sha "$cubin") == "$cubin_sha" ]]
[[ -x "$client" && -x "$replay" && -x "$verify" ]]
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
mkdir -- "$out"
cd -- "$out"
printf '%s\n' "$device" > device.csv
cp -- "$go" GO.json
printf 'CUDA_VISIBLE_DEVICES=%s\nCUDA_DISABLE_PTX_JIT=%s\nCUDA_DISABLE_JIT=%s\nCUDA_FORCE_PTX_JIT=unset\nCUDA_FORCE_JIT=unset\n' \
    "$CUDA_VISIBLE_DEVICES" "$CUDA_DISABLE_PTX_JIT" "$CUDA_DISABLE_JIT" > cuda-environment.txt
for member in "$client" "$replay" "$verify" "$checkpoint" "$tokenizer" "$manifest" "$cubin"; do
    printf '%s %s\n' "$(wc -c < "$member")" "${member##*/}"
done > input-bytes.txt
"$verify" "$tokenizer" fixtures .
for fixture in single history; do
    for cap in 1 8; do
        key="$fixture.cap$cap"
        client_rc=0
        /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$key.client.time" \
            "$client" --butterfly-v4 "$manifest" "$manifest_sha" "$checkpoint" "$tokenizer" \
            "$fixture.messages.json" "$cap" --trace "$key.client.json" > "$key.reply" 2> "$key.client.stderr" || client_rc=$?
        printf "%s\n" "$client_rc" > "$key.client.exit"
        [[ -s "$key.client.json" ]] || { echo "missing client trace for $key (exit $client_rc)" >&2; exit 1; }
        /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$key.physical.time" \
            "$replay" "$checkpoint" "$cubin" "$cubin_sha" "$fixture.prefix.json" "$cap" \
            > "$key.physical.json" 2> "$key.physical.stderr"
        "$verify" "$tokenizer" compare "$cap" "$fixture.prefix.json" "$key.client.json" "$key.physical.json" "$key.reply"
        [[ $client_rc == 0 ]] || { echo "client refused $key (exit $client_rc)" >&2; exit 1; }
    done
done
find . -maxdepth 1 -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 > COMPLETE

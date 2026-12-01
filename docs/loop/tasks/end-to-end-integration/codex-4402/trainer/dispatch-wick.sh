#!/usr/bin/env bash
# Usage: dispatch-wick.sh RUN PHASE GO GO_SHA FIT_MD [ROSTER ROSTER_SHA]
set -euo pipefail
umask 077
[[ $# == 5 || $# == 7 ]]
run=$(realpath "$1")
phase=$2
go=$(realpath "$3")
go_sha=$4
fit=$(realpath "$5")
dispatch=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs
source_dir="$run/trainer-source"
inventory="$run/trainer-source.sha256"
binary="$run/trainer-target/release/v4-full-reply-train"

hash() {
    sha256sum -- "$1" | cut -d' ' -f1
}
field() {
    jq -er "$1" "$go"
}
[[ $(hash "$go") == "$go_sha" ]]
[[ $(field .mode) == "$phase" ]]
[[ $(hash "$fit") == "$(field .fit_sha256)" ]]
[[ $(hash "$inventory") == "$(field .source_sha256)" ]]
(cd "$source_dir" && sha256sum --strict --check --status "$inventory")
[[ $(hash "$binary") == "$(field .executable_sha256)" ]]
[[ $(hash "$dispatch/ordinary.sm89.cubin") == "$(field .cubin_sha256)" ]]
gpu=$(field .gpu_uuid)
[[ "$gpu" == GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 ]]

case "$phase" in
    finite)
        [[ $# == 5 ]]
        args=(finite-weighting "$run/finite" "$go" "$go_sha")
        ;;
    train)
        [[ $# == 7 ]]
        roster=$(realpath "$6")
        [[ $(hash "$roster") == "$7" ]]
        args=(train-weighting "$dispatch/checkpoint.uorbfy04" "$dispatch/tokenizer.json" "$roster" "$7"
            "$run/finite/COMPLETE.json" "$run/fit" "$go" "$go_sha")
        ;;
    *) exit 2 ;;
esac

exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
clients=$(nvidia-smi --id "$gpu" --query-compute-apps=pid --format=csv,noheader,nounits)
memory=$(nvidia-smi --id "$gpu" --query-gpu=memory.used --format=csv,noheader,nounits)
[[ -z "$clients" && "$memory" == 4 ]]
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_JIT=1 CUDA_DISABLE_PTX_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec "$binary" "${args[@]}"

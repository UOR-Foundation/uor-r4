#!/usr/bin/env bash
# [codex] Run one independently released phase on the exclusive Wick device.
set -euo pipefail
umask 077
run=$1
mode=$2
roster=$3
roster_pin=$4
go=$5
go_pin=$6
cd "$run"
parent=/mnt/plexpool/uor-r4-corpus/runs/codex-4398-fit.WLhbTp7V/fit/true/model.uorbfy04
binary="$run/trainer/v4-finality-train"
printf '%s  %s\n' "$go_pin" "$go" | sha256sum --strict --check -
(cd trainer-source && sha256sum --quiet --strict -c "$run/trainer/source.sha256")
sha256sum --quiet --strict -c trainer/executable-and-cubin.sha256
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
export CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi --id "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
case "$mode" in
    finite)
        exec "$binary" finite "$parent" "$roster" "$roster_pin" "$run/finite" "$go" "$go_pin"
        ;;
    train)
        (cd finite && sha256sum --quiet --strict -c members.sha256)
        exec "$binary" train "$parent" "$roster" "$roster_pin" "$run/finite/COMPLETE.json" "$run/fit" "$go" "$go_pin"
        ;;
    *)
        echo "Expected finite or train" >&2
        exit 2
        ;;
esac

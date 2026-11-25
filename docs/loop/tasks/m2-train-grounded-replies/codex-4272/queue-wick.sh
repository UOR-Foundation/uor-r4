#!/usr/bin/env bash
# Yield to the previous research replay and to every existing CUDA process.
set -euo pipefail
run=$(realpath "${1:?sealed experiment root}")
previous=$(realpath "${2:?earlier physical replay}")
lease=$(realpath "${3:?Wick GPU lease wrapper}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$run")" = zfs
exec 8>"$run/physical-owner.lock"
flock -n 8
prior_pid=$(cat "$previous/replay-queue-v2/queue.pid")
[[ $prior_pid =~ ^[0-9]+$ ]]
while kill -0 "$prior_pid" 2>/dev/null && ! grep -q 'completed 21 legs' "$previous/replay-queue-v2/queue.log"; do
    sleep 15
done
while :; do
    occupant=$(nvidia-smi --query-compute-apps=pid --format=csv,noheader,nounits)
    if [[ -n $occupant ]]; then sleep 10; continue; fi
    launch="$run/physical-launch-$(date -u +%Y%m%dT%H%M%S%N)"
    code=0
    bash "$lease" "$launch" bash "$run/input/run-gpu.sh" "$run/input" "$run/physical-wick-v1" || code=$?
    if [[ $code == 75 && -e $launch/unavailable.txt ]]; then sleep 2; continue; fi
    exit "$code"
done

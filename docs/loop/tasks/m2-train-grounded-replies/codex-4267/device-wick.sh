#!/usr/bin/env bash
set -euo pipefail
session=$(realpath -m "${1:?new launch receipt directory}")
shift
test "$#" -gt 0
mkdir "$session"
lock="$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$session")" = zfs
test -f "$lock"
exec 9>>"$lock"
if ! flock -n 9; then
    echo 'Wick GPU lease is held' > "$session/unavailable.txt"
    exit 75
fi
date -u +%FT%T.%NZ > "$session/started-at.txt"
nvidia-smi --query-gpu=index,name,uuid,driver_version,memory.free --format=csv,noheader > "$session/device.txt"
nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader > "$session/other-jobs.txt"
if test -s "$session/other-jobs.txt"; then
    echo 'Another compute process is present' > "$session/unavailable.txt"
    exit 75
fi
test "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits --id=0)" -ge 4096
export CUDA_VISIBLE_DEVICES=0
export LD_LIBRARY_PATH="/usr/local/cuda/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
printf '%q ' "$@" > "$session/command.txt"
printf '\n' >> "$session/command.txt"
result=0
/usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$session/resources.txt" \
    "$@" > "$session/stdout.log" 2> "$session/stderr.log" || result=$?
date -u +%FT%T.%NZ > "$session/finished-at.txt"
printf '%s\n' "$result" > "$session/exit-code.txt"
(cd "$session" && sha256sum *.txt *.log > SHA256SUMS)
exit "$result"

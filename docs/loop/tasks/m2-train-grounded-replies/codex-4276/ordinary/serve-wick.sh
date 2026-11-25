#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
models=$(realpath "${1:?sealed quartet artifacts}")
out=$(realpath -m "${2:?new serving directory}")
on_wick
case "$out" in "$root"/ordinary-serving-*) ;; *) exit 2 ;; esac
(cd "$models" && sha256sum --strict --quiet -c packaged.sha256)
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
mapfile -t arms < "$models/arms.txt"
case "${#arms[@]}" in 1|2) ;; *) exit 2 ;; esac
# Keep the total number of concurrent ordinary clients at the previously used four.
export UOR_ROLE_ACTION_WORKERS=$((4 / ${#arms[@]}))
pids=()
for arm in "${arms[@]}"; do
    (
        bash "$here/capture-wick.sh" "$models" regress "$arm" "$out/$arm-regress"
        bash "$here/capture-wick.sh" "$models" dev "$arm" "$out/$arm-dev"
    ) > "$out/$arm.log" 2>&1 &
    pids+=("$!")
done
status=0
for pid in "${pids[@]}"; do wait "$pid" || status=1; done
test "$status" = 0
for arm in "${arms[@]}"; do
    (cd "$out/$arm-regress" && sha256sum --strict --quiet -c lane.sha256)
    (cd "$out/$arm-dev" && sha256sum --strict --quiet -c lane.sha256)
done
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && sha256sum start.utc complete.utc ./*/lane.sha256 > serving.sha256)

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
raw=$(realpath "${2:?raw result directory}")
out=$(realpath -m "${3:?new graded output directory}")
digest=${4:?detached FIT digest}
g="$r/grade"
"$g/verify-fit.sh" "$r" "$digest"
(cd "$raw" && sha256sum predecessor.json native.json authenticated.json wrong-address.json | cmp - raw.sha256)
"$g/score.sh" "$r/capture/primary" "$raw" "$out" "$r/shared"

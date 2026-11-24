#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed package root}")
raw=$(realpath "${2:?raw output directory}")
out=$(realpath -m "${3:?new score directory}")
digest=${4:?detached FIT digest}
"$r/grade/verify-fit.sh" "$r" "$digest"
(
  cd "$raw"
  diff -u <(printf '%s\n' home.json native.json predecessor.json stop.json) \
    <(awk '{print $2}' raw.sha256 | LC_ALL=C sort)
  sha256sum --quiet --strict -c raw.sha256
)
"$r/grade/score.sh" "$r/capture/primary" "$raw" "$out" "$r/shared"

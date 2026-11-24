#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?original Wick run}")
dest=$(realpath -m "${2:?new empty replay root}")
mkdir "$dest"
bash "$r/analysis/dispatch-wick.sh" "$r" "$dest/results"
for arm in prior-clean prior-transient prior-fallback clean-off clean-on transient-off transient-on persistent-off persistent-on; do
  cmp "$r/results/$arm.json" "$dest/results/$arm.json"
done
bash "$r/grade/grade-wick.sh" "$r" "$dest/results" "$dest/grade"
(cd "$dest/grade" && sha256sum --strict --quiet -c "$r/grade/results/READBACK.sha256")
cmp "$r/grade/results/READBACK.sha256" "$dest/grade/READBACK.sha256"
echo 'Nine raw arrays, per-attempt grades and paired comparison replayed byte for byte.'

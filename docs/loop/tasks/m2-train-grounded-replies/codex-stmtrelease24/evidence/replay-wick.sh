#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed Wick root}")
lane=${2:?lane}
out=$(realpath -m "${3:?new replay root}")
detached=${4:?independent FIT digest}
mkdir "$out"
bash "$r/analysis/dispatch-wick.sh" "$r" "$lane" "$out/results" "$detached"
cmp "$r/results/$lane/raw.sha256" "$out/results/raw.sha256"
(cd "$out/results" && sha256sum --quiet --strict -c "$r/results/$lane/raw.sha256")
bash "$r/grade/grade-wick.sh" "$r" "$lane" "$out/results" "$out/grades"
cmp "$r/grades/$lane/graded.sha256" "$out/grades/graded.sha256"
echo "All $lane arms, ordinary transcripts where present, and per-row grades reproduced byte for byte."

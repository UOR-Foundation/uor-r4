#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
raw=$(realpath "${2:?raw result directory}")
out=$(realpath -m "${3:?new graded output directory}")
digest=${4:?detached FIT digest}
g="$r/grade"
"$g/verify-fit.sh" "$r" "$digest"
(cd "$g" && sha256sum --quiet --strict -c dispatch-inputs.sha256)
prior="$(dirname "$r")/20261124-codex-posthomerelease"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$prior/results/runtime.sha256")
sha256sum "$g/FIT.sha256" "$prior/writer/target/release/statement-release"   "$r/writer/target/release/statement-release" "$d11"   "$(dirname "$r")/20261124-codex-factbind/reader/bin/native-fact-reader" | cmp - "$raw/runtime.sha256"
"$g/grade-offline.sh" "$r" "$raw" "$out" "$digest"

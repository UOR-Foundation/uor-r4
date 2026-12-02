#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel root}")
arm=${2:?recovered or stock}
out=$(realpath -m "${3:?new anchor output root}")
case "$arm" in
    stock) mode=native; options=() ;;
    recovered) mode=correct; options=(--question-reader-job-anchor question --question-reader-repeat-next generated) ;;
    *) exit 2 ;;
esac
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256 "$arm.sha256")
bin=$(sed 's/.*  //' "$panel/$arm.sha256")
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
for group in fresh regress stops; do
    bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$bin" "$out/$group.raw" "$mode" "${options[@]}"
    bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$out/$group.raw" "$out/$group.grade"
    (cd "$out/$group.raw" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
    (cd "$out/$group.grade" && sha256sum --strict --quiet -c grade.sha256 inputs.sha256)
done
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && sha256sum {fresh,regress,stops}.{raw/raw,grade/grade}.sha256 start.utc end.utc > anchor.sha256)
(cd "$out" && sha256sum --strict --quiet -c anchor.sha256 && sha256sum anchor.sha256)

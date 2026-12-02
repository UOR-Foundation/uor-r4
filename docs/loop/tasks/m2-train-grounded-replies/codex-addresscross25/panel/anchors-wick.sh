#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel root}")
arm=${2:?ordinary or correct}
out=$(realpath -m "${3:?new anchor output root}")
case "$arm" in
    ordinary) binding=anchor-executable.sha256; mode=anchor ;;
    correct) binding=anchor-correct-executable.sha256; mode=correct ;;
    *) exit 2 ;;
esac
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256 "$binding")
bin=$(sed 's/.*  //' "$panel/$binding")
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
for group in fresh regress historical; do
    bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$bin" "$out/$group.raw" "$mode"
    bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$out/$group.raw" "$out/$group.grade"
done
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && sha256sum {fresh,regress,historical}.{raw/raw,grade/grade}.sha256 start.utc end.utc > anchor.sha256)

#!/usr/bin/env bash
# Start a new sibling result set with the sealed inputs still at their recorded paths.
set -euo pipefail
original=$(realpath "${1:?sealed original}")
dest=$(realpath -m "${2:?unused sibling directory}")
test "$(dirname "$original")" = "$(dirname "$dest")"
test ! -e "$dest"
(cd "$original/grade" && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
mkdir "$dest" "$dest/grade"
ln -s "$original/capture" "$dest/capture"
cp "$original/grade/FIT.sha256" "$dest/grade/"
while IFS= read -r path; do
  case "$path" in
    /*) ;;
    *) mkdir -p "$dest/grade/$(dirname "$path")"; cp -p "$original/grade/$path" "$dest/grade/$path" ;;
  esac
done < <(cut -c67- "$original/grade/FIT.sha256")
bash "$original/analysis/dispatch-wick.sh" "$dest" "$original/grade/FIT.sha256"
for arm in prior baseline native eq1 eq2 eq3 ge1 ge2 ge3; do
  cmp "$dest/results/$arm.json" "$original/results/$arm.json"
done
bash "$original/analysis/recount-wick.sh" "$dest"
cmp "$dest/recount/summary.json" "$original/recount/summary.json"
echo 'Nine streams and returned decision and first-error recount reproduced byte for byte.'

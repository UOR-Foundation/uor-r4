#!/usr/bin/env bash
# Use the original sealed input locations and keep all reproduced outputs separate.
set -euo pipefail
original=$(realpath "${1:?original sealed Wick run root}")
dest=$(realpath -m "${2:?unused sibling for replay outputs}")
test "$(dirname "$original")" = "$(dirname "$dest")"
test ! -e "$dest"
(cd "$original/grade" && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
mkdir "$dest" "$dest/grade"
ln -s "$original/capture" "$dest/capture"
cp "$original/grade/FIT.sha256" "$dest/grade/"
while IFS= read -r path; do
  case "$path" in
    /*) ;; # Absolute dependencies were verified in place.
    *) cp -p "$original/grade/$path" "$dest/grade/$path" ;;
  esac
done < <(cut -c67- "$original/grade/FIT.sha256")
bash "$original/analysis/dispatch-wick.sh" "$dest" "$original/grade/FIT.sha256"
bash "$dest/grade/grade-wick.sh" "$dest"
bash "$original/analysis/recount-wick.sh" "$dest"
bash "$original/analysis/check-identities-wick.sh" "$dest"
for arm in prior native correct neutral; do
  cmp "$dest/results/$arm.json" "$original/results/$arm.json"
done
cmp "$dest/grade/summary.json" "$original/grade/summary.json"
cmp "$dest/grade/joined.json" "$original/grade/joined.json"
cmp "$dest/recount/summary.json" "$original/recount/summary.json"
cmp "$dest/recount/visible-locator-identity.json" "$original/recount/visible-locator-identity.json"
echo '4 raw streams, independent grade, recount and visible-address check matched original bytes'

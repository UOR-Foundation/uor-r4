#!/usr/bin/env bash
# Run from a new directory for each arm. Inputs contain only literal user scripts during serving.
set -euo pipefail
test "$#" -eq 6
panel=$(realpath "$1")
models=$(realpath "$2")
client=$(realpath "$3")
prior=$(realpath "$4")
arm=$5
out=$(realpath -m "$6")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
(cd "$models" && sha256sum --strict --quiet -c models.sha256)
case "$arm" in
  stock) model="$prior/signed/parent.d11";;
  previous) model="$prior/fit/legacy-admit.d11";;
  native-all|native-right|native-left|ordered-all|permuted-all|ordered-right|ordered-left)
    model="$models/$arm.d11"
    expected=$(jq -er --arg a "$arm" '.[]|select(.arm==$a)|.sha256' "$models/manifest.json")
    test "$(sha256sum "$model"|cut -d' ' -f1)" = "$expected";;
  *) exit 2;;
esac
mkdir "$out"
mkdir "$out"/{raw,grade}
sha256sum "$client" "$panel/freeze.sha256" "$models/models.sha256" "$0" > "$out/dispatch.sha256"
for cohort in held regress stops; do
  bash "$panel/recipe/capture-wick.sh" "$panel" "$cohort" "$client" "$model" "$prior/signed/tokenizer.json" "$out/raw/$cohort"
  bash "$panel/recipe/grade-wick.sh" "$panel" "$cohort" "$out/raw/$cohort" "$out/grade/$cohort"
done
date -u +%FT%TZ > "$out/complete.utc"

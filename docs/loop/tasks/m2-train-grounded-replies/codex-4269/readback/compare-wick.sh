#!/usr/bin/env bash
set -euo pipefail
test "$#" -eq 3
before=$(realpath "$1")
after=$(realpath "$2")
out=$(realpath -m "$3")
recipe=$(realpath "$(dirname "$0")")
(cd "$before" && sha256sum --strict --quiet -c readback.sha256 references.sha256)
(cd "$after" && sha256sum --strict --quiet -c readback.sha256 references.sha256)
mkdir "$out"
jq -en --slurpfile a "$before/readback.json" --slurpfile b "$after/readback.json" \
  -f "$recipe/compare.jq" > "$out/comparison.json"
sha256sum "$before/readback.sha256" "$after/readback.sha256" "$recipe/compare.jq" \
  "$recipe/compare-wick.sh" > "$out/references.sha256"
(cd "$out" && sha256sum comparison.json references.sha256 > comparison.sha256)

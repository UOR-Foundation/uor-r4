#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
raw=$(realpath "${2:?raw result directory}")
out=$(realpath -m "${3:?new graded output directory}")
digest=${4:?detached FIT digest}
g="$r/grade"
c="$r/capture/v2/primary"
past="$(dirname "$r")/20261124-codex-stmtrelease"
(cd "$g" && echo "$digest  FIT.sha256" | sha256sum --quiet --strict -c - &&
  sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256)
(cd "$raw" && sha256sum --quiet --strict -c raw.sha256)
mkdir "$out"
jq -e -L "$g" --slurpfile vocab "$g/finite/vocab.json" --slurpfile donor "$past/release/donors.json" \
  --slurpfile blind "$c/blind.json" --slurpfile spans "$c/spans.json" --slurpfile first "$c/first-home.json" \
  --slurpfile pending "$c/pending.json" --slurpfile swapped "$c/pending-swapped.json" \
  --slurpfile previous "$raw/predecessor.json" --slurpfile native "$raw/native.json" \
  --slurpfile correct "$raw/correct.json" --slurpfile control "$raw/swapped.json" \
  -f "$g/grade.jq" "$c/reference.json" > "$out/rows.json"
jq -e -f "$g/summary.jq" "$out/rows.json" > "$out/summary.json"
(cd "$out" && sha256sum rows.json summary.json > SCORES.sha256)

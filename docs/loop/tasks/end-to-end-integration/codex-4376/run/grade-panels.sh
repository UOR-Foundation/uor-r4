#!/usr/bin/env bash
set -euo pipefail
umask 077
w=$(realpath "${1:?coordinator root}")
out=${2:?fresh output}
test -s "$w/served/COMPLETE"; test -s "$w/fit/COMPLETE"
for stage in fit served device; do (cd "$w/$stage" && sha256sum --strict --status -c members.sha256); done
r=/mnt/plexpool/uor-r4-corpus/runs
model="$r/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
tok="$r/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
grader="$w/grader-v1/grader"
printf '%s  %s\n' e7d1a56db3df1c4ad7fbc2aee787bb9124108071747d0f572f8da8cb490c6502 "$grader" | sha256sum --strict --status -c -
mkdir "$out"; cd "$out"
ah=$(sha256sum "$w/fit/aligned.bin" | cut -d' ' -f1)
eh=$(sha256sum "$w/fit/exchanged.bin" | cut -d' ' -f1)
for panel in natural explicit previous; do
    case "$panel" in
      natural) cases="$r/20261128-codex-4376-action-data.XfO8stsp/sealed/cases"; dev="$w/device/cuda.jsonl"; base=0;;
      explicit) cases="$r/20261128-codex-4374-panel.MYIRjSH0/cases"; dev="$r/20261128-codex-4375-supp.Hn8JiBR0/frozen/regression/cuda.jsonl"; base=100000;;
      previous) cases="$r/20261128-codex-4375-census.4cNcNWJR/cases"; dev="$r/20261128-codex-4375-supp.Hn8JiBR0/frozen/natural/cuda.jsonl"; base=200000;;
    esac
    "$grader" "$model" "$tok" "$cases" "$dev" "$w/served/$panel" "$panel" "$base" \
      "$w/fit/aligned-$panel.tsv" "$w/fit/exchanged-$panel.tsv" "$ah" "$eh" > "$panel.json"
done
sha256sum *.json > members.sha256
sha256sum --strict --status -c members.sha256
date -u +%FT%TZ > COMPLETE

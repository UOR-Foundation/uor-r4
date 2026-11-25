#!/usr/bin/env bash
set -euo pipefail
grade=$(cd "$(dirname "$0")" && pwd -P)
ref=$(realpath "${1:?frozen reference.json}")
raw=$(realpath "${2:?frozen raw directory}")
scored=$(realpath "${3:?sealed scores directory}")
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
(cd "$scored" && sha256sum --strict --quiet -c SCORES.sha256 inputs.sha256)
for arm in native entry eos both decoy; do
    for intent in home stop; do
        suffix=
        if [[ "$intent" == stop ]]; then suffix=-stop; fi
        jq -e --arg arm "$arm" --arg intent "$intent" --slurpfile labels "$ref" \
            --slurpfile grade_rows "$scored/rows.json" -f "$grade/verify.jq" "$raw/$arm$suffix.json"
    done
done | jq -es 'select(length==10 and all(.[];.issued==64))'

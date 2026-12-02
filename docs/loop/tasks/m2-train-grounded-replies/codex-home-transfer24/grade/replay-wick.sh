#!/usr/bin/env bash
set -euo pipefail
grade=$(cd "$(dirname "$0")" && pwd -P)
ref=$(realpath "${1:?frozen reference.json}")
raw=$(realpath "${2:?frozen raw directory}")
primary=$(realpath "${3:?primary grades}")
replay=$(realpath -m "${4:?new replay directory}")
bash "$grade/grade-wick.sh" "$ref" "$raw" "$replay"
bash "$grade/verify-wick.sh" "$ref" "$raw" "$replay" > "$replay/raw-verification.json"
for file in arms.json rows.json summary.json inputs.sha256 SCORES.sha256 raw-verification.json; do
    cmp "$primary/$file" "$replay/$file"
done

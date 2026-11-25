#!/usr/bin/env bash
set -euo pipefail
local_recipe=$(realpath "$(dirname "$0")")
root=$(realpath "${1:?second study panel root on Wick}")
stage="$root/recipe-staged"
first=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homeentryretry/panel/frozen
mkdir "$stage"
(cd "$first" && sha256sum --strict --quiet -c freeze.sha256)
cp "$first/recipe"/{compare.jq,controls-wick.sh,grade-wick.sh,grade.jq,run-wick.sh,summarize.jq} "$stage/"
sed 's/panel.rows.len() != 192/panel.rows.len() != 96/' "$first/recipe/targets.rs" > "$stage/targets.rs"
sed 's/208 scripts/112 scripts/' "$first/recipe/seal-wick.sh" > "$stage/seal-wick.sh"
cp "$local_recipe"/{design.json,registration.md,validate-design.jq,prepare-wick.sh,stage-and-seal-wick.sh} "$stage/"
bash "$stage/seal-wick.sh" "$root/frozen"

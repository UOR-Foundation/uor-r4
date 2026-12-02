#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
r=$(realpath "${1:?separate confirmation run on Wick}")
stage=$(realpath -m "${2:-$r/panel/recipe-stage}")
prior=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction/panel/frozen
(cd "$prior" && sha256sum --strict --quiet -c freeze.sha256)
mkdir "$stage"
cp "$prior/recipe"/{compare.jq,controls-wick.sh,grade-wick.sh,grade.jq,home-action-fixtures.jq,\
summarize.jq,targets.rs,validate-design.jq} "$stage/"
sed -e 's/fresh, regress or historical/fresh, regress, historical or abstain/' \
    -e 's/fresh|regress|historical)/fresh|regress|historical|abstain)/' \
    -e '/^case "$setname"/a\
if [[ $setname == abstain && ( $arm == correct || $arm == swapped ) ]]; then\
    echo "Abstention cases have no supplied action" >&2; exit 2\
fi' "$prior/recipe/run-wick.sh" > "$stage/run-wick.sh"
cp "$recipe"/{design.json,registration.md,abstain-targets.rs,prepare-wick.sh,validate-abstain.jq,\
abstain-grade-wick.sh,abstain.jq,anchor-wick.sh,seal-wick.sh,stage-wick.sh} "$stage/"
for f in "$stage"/*.sh; do bash -n "$f"; done
bash "$stage/seal-wick.sh" "$r/panel/frozen" "$r/preflight/ORDER.md"

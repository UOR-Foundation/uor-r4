#!/usr/bin/env bash
set -euo pipefail
source "${1:?registered fixed-window paths.sh}"
models=$(realpath "${2:?fitted relation artifacts}")
ordinary=$(realpath "${3:?sealed relation ordinary lanes}")
scorer=$(realpath "${4:?predecessor readback.jq}")
out=$(realpath -m "${5:?new relation comparison directory}")
on_wick
verify_chain
check_hash 19f91f6ff02f9d3c8a2acc15c4d0470624f3250be39b0090c47437fe29789430 "$scorer"
case "$out" in "$root"/relation-comparison-*) ;; *) exit 2 ;; esac
(cd "$models" && sha256sum --strict --quiet -c models.sha256)
mkdir "$out"
for cohort in dev regress; do
    here="$out/$cohort"
    mkdir "$here"
    if [[ $cohort == dev ]]; then
        stock="$joint/eval/stock-dev-v1/rows.json"
        signed_rows="$joint/eval/signed-dev-v1/rows.json"
        joint_rows="$joint/eval/joint-dev-v1/rows.json"
        jq -se 'add|select(length==512)' "$panel"/fold-*/held/reference.json > "$here/reference.json"
    else
        signed_rows="$joint/eval/baseline-regress-v1/grade/rows.json"
        stock=$signed_rows
        joint_rows="$joint/eval/joint-regress-v1/grade/rows.json"
        cp "$frozen/regress/reference.json" "$here/reference.json"
    fi
    for arm in matched displaced; do
        lane="$ordinary/$arm/$cohort"
        test -s "$lane/complete.utc"
        (cd "$lane" && sha256sum --strict --quiet -c lane.sha256 inputs.sha256)
    done
    jq -en --slurpfile stock "$stock" --slurpfile joint "$joint_rows" --slurpfile signed "$signed_rows" \
        --slurpfile matched "$ordinary/matched/$cohort/rows.json" \
        --slurpfile displaced "$ordinary/displaced/$cohort/rows.json" \
        '{stock:$stock[0],joint:$joint[0],signed:$signed[0],matched:$matched[0],displaced:$displaced[0]}' > "$here/arms.json"
    jq -en --slurpfile reference "$here/reference.json" --slurpfile stock "$stock" \
        --slurpfile arms "$here/arms.json" --slurpfile codec "$codec" -f "$scorer" > "$here/readback.json"
    jq -e --slurpfile matched "$models/matched/summary.json" \
        --slurpfile displaced "$models/displaced/summary.json" -f "$(dirname "$0")/ordinary-summary.jq" \
        "$here/readback.json" > "$here/summary.json"
done
sha256sum "$0" "$scorer" "$models/models.sha256" "$ordinary"/*/*/lane.sha256 > "$out/inputs.sha256"
(cd "$out" && sha256sum inputs.sha256 {dev,regress}/{reference.json,arms.json,readback.json,summary.json} > comparison.sha256)

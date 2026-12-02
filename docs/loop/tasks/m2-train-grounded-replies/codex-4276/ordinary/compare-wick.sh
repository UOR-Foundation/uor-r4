#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
models=$(realpath "${1:?sealed quartet artifacts}")
controls=$(realpath "${2:?verified historical controls}")
served=$(realpath "${3:?sealed treatment captures}")
predecessor_score=$(realpath "${4:?unchanged 4272 readback.jq}")
out=$(realpath -m "${5:?new comparison directory}")
on_wick
case "$out" in "$root"/ordinary-comparison-*) ;; *) exit 2 ;; esac
check_hash 19f91f6ff02f9d3c8a2acc15c4d0470624f3250be39b0090c47437fe29789430 "$predecessor_score"
(cd "$controls" && sha256sum --strict --quiet -c verified.sha256 controls.sha256)
(cd "$models" && sha256sum --strict --quiet -c packaged.sha256)
array() {
    local cohort=$1 stock=$2 joint=$3 signed=$4
    local jq_args=(--slurpfile stock "$stock" --slurpfile joint "$joint" --slurpfile signed "$signed")
    # shellcheck disable=SC2016
    local map='{stock:$stock[0],joint:$joint[0],signed:$signed[0]'
    while read -r arm; do
        local lane="$served/$arm-$cohort"
        test -s "$lane/complete.utc"
        (cd "$lane" && sha256sum --strict --quiet -c lane.sha256 inputs.sha256)
        jq_args+=(--slurpfile "$arm" "$lane/rows.json")
        map+=",$arm:\$$arm"'[0]'
    done < "$models/arms.txt"
    jq -en "${jq_args[@]}" "$map}"
}
mkdir "$out"
for cohort in dev regress; do
    d="$out/$cohort"
    mkdir "$d"
    if [[ $cohort == dev ]]; then
        stock="$joint/eval/stock-dev-v1/rows.json"
        signed_rows="$joint/eval/signed-dev-v1/rows.json"
        joint_rows="$joint/eval/joint-dev-v1/rows.json"
        jq -se 'add|select(length==512)' "$panel"/fold-*/held/reference.json > "$d/reference.json"
    else
        signed_rows="$joint/eval/baseline-regress-v1/grade/rows.json"
        stock=$signed_rows
        joint_rows="$joint/eval/joint-regress-v1/grade/rows.json"
        cp "$frozen/regress/reference.json" "$d/reference.json"
    fi
    array "$cohort" "$stock" "$joint_rows" "$signed_rows" > "$d/arms.json"
    jq -en --slurpfile reference "$d/reference.json" --slurpfile stock "$stock" \
        --slurpfile arms "$d/arms.json" --slurpfile codec "$codec" -f "$predecessor_score" > "$d/readback.json"
    jq -e --slurpfile registration "$d/reference.json" -f "$here/summary.jq" "$d/readback.json" > "$d/summary.json"
    jq -c -f "$here/cases.jq" "$d/readback.json" > "$d/cases.jsonl"
    jq -s 'map(select(.example))' "$d/cases.jsonl" > "$d/examples.json"
    jq -c '.pairs[]' "$d/readback.json" > "$d/pairs.jsonl"
done
sha256sum "$0" "$here/summary.jq" "$here/cases.jq" "$predecessor_score" "$controls/verified.sha256" \
    "$models/packaged.sha256" "$served"/*/lane.sha256 > "$out/inputs.sha256"
(cd "$out" && sha256sum inputs.sha256 {dev,regress}/{reference.json,arms.json,readback.json,summary.json,cases.jsonl,examples.json,pairs.jsonl} > comparison.sha256)

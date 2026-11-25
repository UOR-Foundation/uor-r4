#!/usr/bin/env bash
set -euo pipefail
test "$#" -eq 3
score=$(realpath "$1")
cohort=$2
out=$(realpath -m "$3")
test "$(hostname -s)" = wick
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/20261125-codex-joint-paired-margins"
eval="$root/eval"
codec="$runs/20261125-codex-instruction-admission-phase-archive/payload/signed/tokenizer.json"
case "$out" in "$eval"/*) ;; *) exit 2 ;; esac
mkdir "$out"

verify_grade() {
    local lane=$1
    if [[ -f "$lane/readback.sha256" ]]; then
        (cd "$lane" && sha256sum --strict --quiet -c readback.sha256)
    fi
    (cd "$lane/grade" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
}
case "$cohort" in
    regress)
        frozen="$runs/20261125-codex-window-pair-ending/panel/frozen-v2"
        (cd "$frozen" && sha256sum --strict --quiet -c freeze.sha256)
        reference="$frozen/regress/reference.json"
        historical="$eval/historical-regress-v1"
        signed="$eval/baseline-regress-v1"
        independent="$eval/independent-regress-v1"
        joint="$eval/joint-regress-v1"
        for lane in "$historical" "$signed" "$independent" "$joint"; do
            verify_grade "$lane"
        done
        stock="$signed/grade/rows.json"
        jq -en --slurpfile signed "$signed/grade/rows.json" --slurpfile historical "$historical/grade/rows.json" \
            --slurpfile independent "$independent/grade/rows.json" --slurpfile joint "$joint/grade/rows.json" \
            '{signed:$signed[0],historical:$historical[0],independent:$independent[0],joint:$joint[0]}' \
            > "$out/arms.json"
        ;;
    dev)
        panel="$root/panel/dev-v1"
        (cd "$panel" && sha256sum --strict --quiet -c SHA256SUMS TRAIN-RECEIPT.sha256)
        jq -se 'add|select(length==512)' "$panel"/fold-*/held/reference.json > "$out/reference.json"
        reference="$out/reference.json"
        for arm in stock signed independent joint; do
            lane="$eval/$arm-dev-v1"
            (cd "$lane" && sha256sum --strict --quiet -c lane.sha256 inputs.sha256)
            for fold in {0..7}; do verify_grade "$lane/fold-$fold"; done
        done
        stock="$eval/stock-dev-v1/rows.json"
        jq -en --slurpfile signed "$eval/signed-dev-v1/rows.json" \
            --slurpfile independent "$eval/independent-dev-v1/rows.json" \
            --slurpfile joint "$eval/joint-dev-v1/rows.json" \
            '{signed:$signed[0],independent:$independent[0],joint:$joint[0]}' > "$out/arms.json"
        ;;
    fresh)
        panel="$root/panel/fresh-v1"
        (cd "$eval" && sha256sum --strict --quiet -c fresh-exposure-approved.sha256)
        (cd "$panel" && sha256sum --strict --quiet -c SHA256SUMS pre-exposure.sha256)
        reference="$panel/ordinary/held/reference.json"
        for arm in stock signed independent joint; do verify_grade "$eval/$arm-fresh-v1"; done
        stock="$eval/stock-fresh-v1/grade/rows.json"
        jq -en --slurpfile signed "$eval/signed-fresh-v1/grade/rows.json" \
            --slurpfile independent "$eval/independent-fresh-v1/grade/rows.json" \
            --slurpfile joint "$eval/joint-fresh-v1/grade/rows.json" \
            '{signed:$signed[0],independent:$independent[0],joint:$joint[0]}' > "$out/arms.json"
        ;;
    *) exit 2 ;;
esac
jq -en --slurpfile reference "$reference" --slurpfile stock "$stock" \
    --slurpfile arms "$out/arms.json" --slurpfile codec "$codec" -f "$score" > "$out/readback.json"
jq 'del(.rows,.pairs)' "$out/readback.json" > "$out/summary.json"
jq -c '.rows[]' "$out/readback.json" > "$out/rows.jsonl"
jq -c '.pairs[]' "$out/readback.json" > "$out/pairs.jsonl"
sha256sum "$0" "$score" "$reference" "$stock" "$codec" > "$out/inputs.sha256"
(cd "$out" && sha256sum arms.json readback.json summary.json rows.jsonl pairs.jsonl inputs.sha256 > readback.sha256)

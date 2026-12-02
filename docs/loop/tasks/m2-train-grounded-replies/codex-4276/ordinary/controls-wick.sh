#!/usr/bin/env bash
# Authenticate the previous controls in place without executing a model.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
out=$(realpath -m "${1:?new control validation directory}")
on_wick
case "$out" in "$root"/ordinary-controls-*) ;; *) exit 2 ;; esac
verify_chain
mkdir "$out"
for arm in stock signed joint; do
    lane="$joint/eval/$arm-dev-v1"
    (cd "$lane" && sha256sum --strict --quiet -c lane.sha256 inputs.sha256)
    for fold in {0..7}; do
        case $arm in
            stock) model=$stock_model ;;
            signed) model=$signed_model ;;
            joint) model="$prior_models/fold-$fold/ordered-all.d11" ;;
        esac
        (cd "$panel/fold-$fold" && sha256sum --strict --quiet -c freeze.sha256)
        verify_capture "$lane/fold-$fold" "$model" "$panel/fold-$fold/held" 64
    done
    sha256sum "$lane/lane.sha256" >> "$out/controls.sha256"
done
for arm in baseline joint; do
    lane="$joint/eval/$arm-regress-v1"
    model=$signed_model
    [[ $arm != joint ]] || model="$prior_models/fold-8/ordered-all.d11"
    verify_capture "$lane" "$model" "$frozen/regress" 16
    sha256sum "$lane/raw/raw.sha256" "$lane/grade/grade.sha256" >> "$out/controls.sha256"
done
jq -e 'def n(f): map(select(f))|length;
    {conversations:length,reached:n(.reached),earlier_eos:n(.earlier.stop=="eos" and .earlier.ids[-1]==1),
     returned_eos:n(.returned.stop=="eos" and .returned.ids[-1]==1),
     first_copy_rows:n(.first.actual_copy_reads>0),returned_copy_rows:n(.returned.actual_copy_reads>0)} |
    select(.=={conversations:512,reached:512,earlier_eos:512,returned_eos:320,first_copy_rows:0,returned_copy_rows:0})' \
    "$joint/eval/stock-dev-v1/rows.json" > "$out/stock-control.json"
jq -e --slurpfile joint "$joint/eval/joint-regress-v1/grade/rows.json" '
    def exact: map({id, earlier:(.earlier|{ids,stop}), returned:(.returned|{ids,stop})}) | sort_by(.id);
    (length==16) and all(.[];.reached and .earlier.stop=="eos" and .returned.stop=="eos") and
    (exact==($joint[0]|exact))' "$joint/eval/baseline-regress-v1/grade/rows.json" > "$out/retention-controls.json"
sha256sum "$0" "$here/paths.sh" "$panel/SHA256SUMS" "$frozen/freeze.sha256" >> "$out/controls.sha256"
(cd "$out" && sha256sum controls.sha256 stock-control.json retention-controls.json > verified.sha256)

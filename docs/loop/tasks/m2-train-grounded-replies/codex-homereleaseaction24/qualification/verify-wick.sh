#!/usr/bin/env bash
set -euo pipefail
q=$(realpath "${1:?qualification root}")
original=$(realpath "${2:?restored confirmation archive}")
out=$(realpath -m "${3:?new output directory}")
(cd "$q" && sha256sum --strict --quiet -c build.sha256)
(cd "$original" && sha256sum --strict --quiet -c ../files.sha256)
mkdir "$out"; cd "$out"
mkdir matches failures refusals
for mode in stock development; do
    for arm in native wording correct swapped; do
        if [[ "$mode" == stock && "$arm" != native ]]; then continue; fi
        for group in fresh regress historical abstain; do
            if [[ "$group" == abstain && ( "$arm" == correct || "$arm" == swapped ) ]]; then continue; fi
            mkdir "matches/$mode-$group-$arm"
            awk -v mode="$mode" -v arm="$arm" -v group="$group" 'BEGIN{OFS="\t"}{print mode,arm,group,$1,$2}' "$original/raw/$group-$arm/dispatch.tsv"
        done
    done
done > cases.tsv
test "$(wc -l < cases.tsv)" = 836
base=(--discrete "$original/portable/model.d11" --tokenizer "$original/portable/tokenizer.json"
      --protocol 2 --max-tokens 48 --question-reader-pair-agreement --question-reader-role
      --question-reader-cursor --question-reader-home-entry --question-reader-keep-opening)
script="$original/scope-controls/direct.script.json"
for policy in wording stop repeat; do
    for view in plain trace; do
        extra=(); if [[ "$view" == trace ]]; then extra=(--question-reader-trace); fi
        capture="refusals/$policy-$view"
        status=0
        "$q/binaries/stock" "${base[@]}" --question-reader-home-action "$policy" "${extra[@]}" --script "$script" > "$capture.out" 2> "$capture.err" || status=$?
        if [[ "$status" == 0 || -s "$capture.out" ]]; then
            echo "The stock client did not refuse $policy in $view mode" >&2
            exit 1
        fi
        rg -q 'home-release-dev' "$capture.err"
        echo "$status" > "$capture.exit"
    done
done
export q original out
xargs -P4 -n5 bash -c '
    set -euo pipefail
    mode=${@: -5:1}; arm=${@: -4:1}; group=${@: -3:1}; id=${@: -2:1}; policy=${@: -1}
    base=("${@:1:$#-5}"); extra=()
    if [[ "$policy" != none ]]; then extra=(--question-reader-home-action "$policy"); fi
    name="$mode-$group-$arm"
    target="$out/matches/$name/$id"
    "$q/binaries/$mode" "${base[@]}" "${extra[@]}" --question-reader-trace \
       --script "$original/panel/frozen/$group/scripts/$id.json" > "$target.tmp" 2> "$target.err" || {
          mv "$target.tmp" "$out/failures/$name-$id.json"; exit 1; }
    frozen="$original/raw/$group-$arm/trace/$id.json"
    if ! cmp -s "$target.tmp" "$frozen" || ! cmp -s "$target.err" "$original/raw/$group-$arm/trace/$id.txt"; then
        mv "$target.tmp" "$out/failures/$name-$id.json"; exit 1
    fi
    sha256sum "$target.tmp" | cut -d" " -f1 > "$target.sha256"
    rm "$target.tmp" "$target.err"
' qualification "${base[@]}" < cases.tsv
while read -r mode arm group id policy; do
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$mode" "$arm" "$group" "$id" "$policy" "$(cat "matches/$mode-$group-$arm/$id.sha256")"
done < cases.tsv > parity.tsv
awk -F '\t' '$1=="stock"{stock++} $1=="development"{development++} END{if(stock!=180 || development!=656)exit 1; printf "Stock ordinary traces %d/180. Research traces %d/656. Six stock CLI refusals.\n",stock,development}' parity.tsv > verification.txt
(cd refusals && sha256sum * > refusals.sha256)
sha256sum cases.tsv parity.tsv verification.txt refusals/refusals.sha256 > parity.sha256
cat verification.txt

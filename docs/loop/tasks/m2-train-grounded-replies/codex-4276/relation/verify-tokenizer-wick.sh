#!/usr/bin/env bash
set -euo pipefail
source "${1:?frozen fixed-window paths.sh}"
build=$(realpath "${2:?isolated verification build}")
case "$build" in "$root"/relation-tokenizer-verification-v*) ;; *) exit 2 ;; esac
on_wick
verify_chain

new="$build/target/release/uor-chat"
old="$root/relation-build-v1/target/release/uor-chat"
models="$root/relation-models-v1"
observed="$root/relation-ordinary-v1"
out="$build/readback"
mkdir "$out"{,/one-shot}
date -u +%FT%T.%NZ > "$out/start.utc"
(cd "$models" && sha256sum --strict --quiet -c models.sha256)
(cd "$root/relation-build-v1" && sha256sum --strict --quiet -c SOURCES.sha256)

jobs="$out/jobs.tsv"
inputs="$out/input-paths.txt"
printf '%s\n' "$0" "$new" "$old" "$codec" "$models/models.sha256" "$signed_model" \
    "$build/build.log" "$build/tests.log" "$build/binding-tests.log" "$build/source.sha256" > "$inputs"
enqueue() {
    local arm=$1 cohort=$2 fold=$3 mode=$4 model=$5 panel_dir=$6 capture=$7 only_id=${8:-}
    [[ $capture == /* && $model == /* && $panel_dir == /* ]]
    mkdir -p "$out/$arm/$cohort/fold-$fold/$mode"
    printf '%s\n' "$capture/raw.sha256" "$capture/dispatch.sha256" "$panel_dir/runtime-ids.txt" >> "$inputs"
    if [[ -n $only_id ]]; then
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arm" "$cohort" "$fold" "$mode" "$model" "$panel_dir" "$capture" "$only_id" >> "$jobs"
    else
        (cd "$capture" && sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
        while IFS= read -r id; do
            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arm" "$cohort" "$fold" "$mode" "$model" "$panel_dir" "$capture" "$id"
        done < "$panel_dir/runtime-ids.txt" >> "$jobs"
    fi
}
enqueue signed regress 8 trace "$signed_model" "$frozen/regress" "$joint/eval/baseline-regress-v1/raw"
enqueue joint regress 8 trace "$prior_models/fold-8/ordered-all.d11" "$frozen/regress" "$joint/eval/joint-regress-v1/raw"
for arm in matched displaced; do
    enqueue "$arm" regress 8 trace "$models/$arm/fold-8/ordered-all.d11" "$frozen/regress" "$observed/$arm/regress/fold-8/raw"
    witness=
    for fold in {0..7}; do
        model="$models/$arm/fold-$fold/ordered-all.d11"
        held="$panel/fold-$fold/held"
        capture="$observed/$arm/dev/fold-$fold/raw"
        enqueue "$arm" held "$fold" plain "$model" "$held" "$capture"
        if [[ -z $witness ]]; then
            witness=$(jq -rs 'first(.[] | .record.turns[1].role_action_trace as $t |
                select($t.routing.clause.score.selected.target==1 and
                    any($t.steps[]; .candidate.action.kind==2)) | .id) // empty' "$capture/rows.jsonl")
            if [[ -n $witness ]]; then
                enqueue "$arm" held "$fold" trace "$model" "$held" "$capture" "$witness"
                printf '%s\t%s\t%s\t%s\n' "$arm" "$fold" "$witness" "$model" >> "$out/witnesses.tsv"
            fi
        fi
    done
    test -n "$witness"
done
test "$(wc -l < "$jobs")" = 1090
LC_ALL=C sort -u "$inputs" | xargs -r sha256sum > "$out/inputs.sha256"
export new codec out
xargs -P6 -n8 bash -c '
    set -euo pipefail
    arm=$1 cohort=$2 fold=$3 mode=$4 model=$5 panel_dir=$6 capture=$7 id=$8
    result="$out/$arm/$cohort/fold-$fold/$mode/$id"
    flags=()
    if [[ $mode == trace ]]; then flags=(--question-reader-trace); fi
    "$new" --discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 \
        --script "$panel_dir/scripts/$id.json" "${flags[@]}" > "$result.json" 2> "$result.stderr"
    test "$(cat "$capture/$mode/$id.exit")" = 0
    cmp "$result.json" "$capture/$mode/$id.json"
    cmp "$result.stderr" "$capture/$mode/$id.stderr"
    printf "%s\t%s\t%s\t%s\t%s\n" "$arm" "$cohort" "$fold" "$mode" "$id"
' verify-codec < "$jobs" > "$out/checks.unsorted.tsv"
LC_ALL=C sort "$out/checks.unsorted.tsv" > "$out/checks.tsv"
test "$(wc -l < "$out/checks.tsv")" = 1090

while IFS=$'\t' read -r arm fold id model; do
    input="$panel/fold-$fold/held/scripts/$id.json"
    text=$(jq -r '.turns[1].user' "$input")
    tokens=$(jq -r '.turns[1].prompt_ids|join(",")' "$out/$arm/held/fold-$fold/trace/$id.json")
    say=(--say "$text" --tokenizer "$codec" --protocol 2)
    parity=(--prompt-ids "$tokens")
    for mode in say parity; do
        array_name=$mode
        if [[ $array_name == say ]]; then args=("${say[@]}"); else args=("${parity[@]}"); fi
        for version in old new; do
            if [[ $version == old ]]; then binary=$old; else binary=$new; fi
            "$binary" --discrete "$model" --max-tokens 48 --question-reader-trace "${args[@]}" \
                > "$out/one-shot/$arm-$mode-$version.json" 2> "$out/one-shot/$arm-$mode-$version.stderr"
        done
        cmp "$out/one-shot/$arm-$mode-old.json" "$out/one-shot/$arm-$mode-new.json"
        cmp "$out/one-shot/$arm-$mode-old.stderr" "$out/one-shot/$arm-$mode-new.stderr"
    done
done < "$out/witnesses.tsv"

cat "$codec" > "$out/one-shot/alternate-tokenizer.json"
printf '\n' >> "$out/one-shot/alternate-tokenizer.json"
test "$(sha256sum "$codec" | cut -d ' ' -f 1)" != "$(sha256sum "$out/one-shot/alternate-tokenizer.json" | cut -d ' ' -f 1)"
IFS=$'\t' read -r arm fold id model < "$out/witnesses.tsv"
for mode in say script; do
    if [[ $mode == say ]]; then
        args=(--say 'Hello.')
    else
        args=(--script "$panel/fold-$fold/held/scripts/$id.json")
    fi
    if "$new" --discrete "$model" --tokenizer "$out/one-shot/alternate-tokenizer.json" --protocol 2 \
        --max-tokens 48 "${args[@]}" > "$out/one-shot/wrong-$mode.json" 2> "$out/one-shot/wrong-$mode.stderr"; then
        echo "alternate codec unexpectedly accepted for $mode" >&2
        exit 1
    fi
    grep -q 'does not bind this tokenizer SHA-256' "$out/one-shot/wrong-$mode.stderr"
done
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && find . -type f ! -name 'readback.sha256' -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > readback.sha256)

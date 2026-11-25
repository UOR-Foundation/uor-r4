#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?registered Wick run}")
manifest=$(realpath "${2:?pre-run manifest}")
cd "$root"
sha256sum --strict --quiet -c "$manifest"
panel="$root/panel/frozen"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
for anchor in anchor.stock anchor.recovered; do
    (cd "$anchor" && sha256sum --strict --quiet -c anchor.sha256)
done
mkdir raw grades
mkdir -p raw/{fresh,regress,stops} grades/{fresh,regress,stops}
date -u +%FT%T.%NZ > raw/start.utc

capture() {
    local arm=$1 binary=$2 base_action=$3 signed=$4
    shift 4
    local group observed graded known
    for group in fresh regress stops; do
        observed="$root/raw/$group/$arm"
        graded="$root/grades/$group/$arm"
        bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$binary" "$observed" "$base_action" "$@"
        test ! -s "$observed/replay-mismatches.txt"
        jq -es 'if any(.[]; .exit!=0) then error("client process failed")
            else {issued:length, reached:map(select((.record.turns|length)==2))|length} end' \
            "$observed/rows.jsonl" > "$observed.reached"
        if [[ -n $signed ]]; then
            known="$root/$signed/$group.raw"
            cmp "$known/rows.jsonl" "$observed/rows.jsonl"
            for view in plain trace replay; do
                diff -qr "$known/$view" "$observed/$view" > "$observed.$view.parity"
            done
        fi
        bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$observed" "$graded"
    done
}

recovered=(--question-reader-job-anchor question --question-reader-repeat-next generated)
capture stock "$root/binaries/stock" native anchor.stock
capture baseline "$root/binaries/development" correct anchor.recovered "${recovered[@]}"
for entry in native job home; do
    case "$entry" in native) value=native ;; job) value=original ;; home) value=rival ;; esac
    for action in native correct swapped; do
        capture "$entry-$action" "$root/binaries/development" correct '' "${recovered[@]}" \
            --question-reader-repeat-value "$value" --third-policy "$action"
    done
done

for group in fresh regress stops; do
    for arm in native-native baseline; do
        input="raw/$group/$arm"
        jq -c '[.id,[.record.turns[]|[.prompt_ids,.reply_ids,.stop,
                [.question_reader_trace.first[].words],
                (.question_reader_trace.retry|if .==null then null else map(.words) end)]]]' \
            "$input/rows.jsonl" | sha256sum | cut -d' ' -f1 > "$input.words-sha256"
    done
    cmp "raw/$group/native-native.words-sha256" "raw/$group/baseline.words-sha256"
done
(cd raw && sha256sum {fresh,regress,stops}/*/{raw.sha256,runtime.sha256,dispatch.tsv} \
    {fresh,regress,stops}/*.reached {fresh,regress,stops}/*.parity {fresh,regress,stops}/*.words-sha256 > streams.sha256)
(cd grades && sha256sum {fresh,regress,stops}/*/grade.sha256 > grades.sha256)
date -u +%FT%T.%NZ > raw/end.utc

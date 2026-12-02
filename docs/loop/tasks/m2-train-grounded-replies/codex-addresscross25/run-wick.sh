#!/usr/bin/env bash
# Use the sealed conversation and replay runner for each address comparison.
set -euo pipefail
run=$(realpath "${1:?Wick study root}")
gate=$(realpath "${2:?sealed execution manifest}")
cd "$run"
sha256sum --strict --quiet -c "$gate"
panel="$run/panel/frozen"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
for anchor in anchor.ordinary anchor.correct; do
    (cd "$anchor" && sha256sum --strict --quiet -c anchor.sha256)
done
mkdir raw grades
mkdir -p raw/{wrappers,fresh,regress,historical} grades/{fresh,regress,historical}
date -u +%FT%T.%NZ > raw/start.utc
capture() {
    local name=$1 bin=$2 action=$3 anchor=$4
    local group captured graded reference
    for group in fresh regress historical; do
        captured="$run/raw/$group/$name"
        graded="$run/grades/$group/$name"
        bash "$panel/recipe/run-wick.sh" "$panel" "$group" "$bin" "$captured" "$action"
        test ! -s "$captured/replay-mismatches.txt"
        jq -es 'if any(.[]; .exit!=0) then error("ordinary client process failed")
                else {issued:length, reached:map(select((.record.turns|length)==2))|length} end' \
            "$captured/rows.jsonl" > "$captured.reached"
        if [[ -n "$anchor" ]]; then
            reference="$run/$anchor/$group.raw"
            cmp "$reference/rows.jsonl" "$captured/rows.jsonl"
            for view in plain trace replay; do
                diff -qr "$reference/$view" "$captured/$view" > "$captured.$view.parity"
            done
        fi
        bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$captured" "$graded"
    done
}

capture stock "$run/binaries/stock" native anchor.ordinary
capture baseline "$run/binaries/development" correct anchor.correct
for first_job in native question declaration; do
    for next in native generated wrong-user; do
        name="$first_job-$next"
        wrapper="$run/raw/wrappers/$name"
        printf '#!/usr/bin/env bash\nexec %q --question-reader-job-anchor %q --question-reader-repeat-next %q "$@"\n' \
            "$run/binaries/development" "$first_job" "$next" > "$wrapper"
        chmod +x "$wrapper"
        capture "$name" "$wrapper" correct ""
    done
done
for group in fresh regress historical; do
    native="raw/$group/native-native"
    baseline="raw/$group/baseline"
    diff -qr "$native/plain" "$baseline/plain" > "$native.plain.parity"
    for directory in "$native" "$baseline"; do
        jq -c '[.id, [.record.turns[] | [.prompt_ids,.reply_ids,.stop,
               [.question_reader_trace.first[].words],
               (.question_reader_trace.retry | if .==null then null else map(.words) end)]]]' \
            "$directory/rows.jsonl" | sha256sum | cut -d' ' -f1 > "$directory.words-sha256"
    done
    cmp "$native.words-sha256" "$baseline.words-sha256"
done
(cd raw && sha256sum {fresh,regress,historical}/*/{raw.sha256,runtime.sha256,dispatch.tsv} \
    {fresh,regress,historical}/*.reached {fresh,regress,historical}/*.parity \
    {fresh,regress,historical}/*.words-sha256 wrappers/* > streams.sha256)
(cd grades && sha256sum {fresh,regress,historical}/*/grade.sha256 > grades.sha256)
date -u +%FT%T.%NZ > raw/end.utc

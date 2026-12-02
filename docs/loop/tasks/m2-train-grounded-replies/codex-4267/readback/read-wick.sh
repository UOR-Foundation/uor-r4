#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?Wick run root}")
ordinary=$(realpath "${2:?sealed ordinary comparison}")
out=$(realpath -m "${3:?new held-readback output}")
recipe=$(realpath "$(dirname "$0")")
panel="$root/panel/frozen"
case "$out" in "$root"/held-readback-*) ;; *) exit 2 ;; esac
test ! -e "$out"

(
    cd "$panel"
    sha256sum --strict --quiet -c freeze.sha256
)
arms=(stock original legacy legacy-admit)
cohorts=(held regress stops)
for arm in "${arms[@]}"; do
    for cohort in "${cohorts[@]}"; do
        raw="$ordinary/raw/$arm/$cohort"
        grade="$ordinary/grade/$arm/$cohort"
        (cd "$raw" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
        (cd "$grade" && sha256sum --strict --quiet -c grade.sha256)
        test ! -s "$raw/failure-ids.txt"
    done
done

mkdir "$out"
sha256sum "$recipe"/{score.jq,compare.jq,geometry.jq,token-distance.rs,read-wick.sh,witnesses.jq,frame.jq,bank-origin.jq} \
    "$panel"/freeze.sha256 "$root"/fit-v2/fit-words.json "$root"/fit-v2/legacy-admit.d11 \
    > "$out/inputs.sha256"
deps="$root/build/runtime-target/release/deps"
"${RUSTC:-rustc}" --edition=2021 -L "dependency=$deps" \
    --extern "uor_r4_integer=$deps/libuor_r4_integer.rlib" \
    "$recipe/token-distance.rs" -o "$out/token-distance"
for arm in legacy legacy-admit; do
    "$out/token-distance" "$root/fit-v2/$arm.d11" > "$out/$arm-bank.json"
done
jq -en -L "$recipe" --slurpfile bank "$out/legacy-admit-bank.json" \
    --slurpfile control "$out/legacy-bank.json" --slurpfile fit "$root/fit-v2/fit-words.json" \
    --slurpfile lofo "$root/fit-v2/lofo.json" --slurpfile tokenizer "$root/signed/tokenizer.json" \
    --slurpfile train "$root/panel/train-v1/train/teacher.jsonl" \
    -f "$recipe/bank-origin.jq" > "$out/bank-origin.json"
for cohort in "${cohorts[@]}"; do
    ref="$panel/$cohort/reference.json"
    for arm in "${arms[@]}"; do
        raw="$ordinary/raw/$arm/$cohort"
        grade="$ordinary/grade/$arm/$cohort"
        sha256sum "$raw/raw.sha256" "$grade/grade.sha256" >> "$out/inputs.sha256"
        artifact=$(awk 'NR==2 {print $1}' "$raw/dispatch.sha256")
        codec=$(awk 'NR==3 {print $1}' "$raw/dispatch.sha256")
        jq -en --slurpfile ref "$ref" --slurpfile raw "$raw/rows.jsonl" \
            --arg artifact "$artifact" --arg codec "$codec" -f "$recipe/score.jq" > "$out/$cohort-$arm.json"
    done
    jq -en --slurpfile stock "$out/$cohort-stock.json" \
        --slurpfile original "$out/$cohort-original.json" \
        --slurpfile legacy "$out/$cohort-legacy.json" \
        --slurpfile admit "$out/$cohort-legacy-admit.json" \
        --slurpfile stock_grade "$ordinary/grade/stock/$cohort/rows.json" \
        --slurpfile original_grade "$ordinary/grade/original/$cohort/rows.json" \
        --slurpfile legacy_grade "$ordinary/grade/legacy/$cohort/rows.json" \
        --slurpfile admit_grade "$ordinary/grade/legacy-admit/$cohort/rows.json" \
        -f "$recipe/compare.jq" > "$out/$cohort-summary.json"
    jq -en -L "$recipe" --slurpfile ref "$ref" \
        --slurpfile raw "$ordinary/raw/legacy-admit/$cohort/rows.jsonl" \
        --slurpfile distance "$out/legacy-admit-bank.json" --argjson verify true \
        -f "$recipe/geometry.jq" > "$out/$cohort-geometry.json"
done
jq -en --slurpfile ref "$panel/held/reference.json" --slurpfile geometry "$out/held-geometry.json" \
    --slurpfile stock "$out/held-stock.json" --slurpfile legacy "$out/held-legacy.json" \
    --slurpfile admit "$out/held-legacy-admit.json" \
    --slurpfile legacy_trace "$ordinary/raw/legacy/held/rows.jsonl" \
    --slurpfile admit_trace "$ordinary/raw/legacy-admit/held/rows.jsonl" \
    -f "$recipe/witnesses.jq" > "$out/held-witnesses.json"
(cd "$out" && sha256sum ./*.json ./inputs.sha256 > readback.sha256)

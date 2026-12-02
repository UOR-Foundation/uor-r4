#!/usr/bin/env bash
# All model calls use ordinary protocol-2 user scripts. Run arms serially under the cohort worker cap.
set -euo pipefail
test "$#" -eq 7
fit=$(realpath "$1")
panel=$(realpath "$2")
client=$(realpath "$3")
stock=$(realpath "$4")
joint=$(realpath "$5")
codec=$(realpath "$6")
out=$(realpath -m "$7")
recipe=$(realpath "$(dirname "$0")")
test "$(hostname -s)" = wick
test -f "$panel/freeze.sha256"
test -s "$fit/train.json"
test "$(sha256sum "$stock" | cut -d' ' -f1)" = 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
test "$(sha256sum "$joint" | cut -d' ' -f1)" = 0cb1cfa3560f20b5b02a4421dbc125bb15701897ed1cacaa9c1e1549e4743cd1
test "$(sha256sum "$codec" | cut -d' ' -f1)" = a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
jq -e '.gates | .admission or .phase' "$fit/fit-config.json" >/dev/null
mapfile -t arms < <(jq -r '.artifacts[].arm' "$fit/train.json")
test "${#arms[@]}" -gt 0
for arm in "${arms[@]}"; do
    case "$arm" in
        legacy) ;;
        legacy-admit) jq -e '.gates.admission' "$fit/fit-config.json" >/dev/null ;;
        whole|phased) jq -e '.gates.phase' "$fit/fit-config.json" >/dev/null ;;
        whole-admit|phased-admit) jq -e '.gates | .phase and .admission' "$fit/fit-config.json" >/dev/null ;;
        *) exit 2 ;;
    esac
    expected=$(jq -er --arg a "$arm" '.artifacts[] | select(.arm==$a) | .sha256' "$fit/train.json")
    printf '%s  %s\n' "$expected" "$fit/$arm.d11" | sha256sum --strict --quiet -c -
done
mkdir "$out"
mkdir "$out"/{raw,grade,comparison}
sha256sum "$fit/fit-config.json" "$fit/train.json" "$panel/freeze.sha256" "$client" "$stock" "$joint" "$codec" \
    "$0" "$recipe/admission-pairs.jq" > "$out/input.sha256"
for arm in stock original "${arms[@]}"; do
    case "$arm" in
        stock) model="$stock" ;;
        original) model="$joint" ;;
        *) model="$fit/$arm.d11" ;;
    esac
    mkdir "$out/raw/$arm" "$out/grade/$arm" "$out/comparison/$arm"
    for cohort in held regress stops; do
        raw="$out/raw/$arm/$cohort"
        grade="$out/grade/$arm/$cohort"
        bash "$panel/recipe/capture-wick.sh" "$panel" "$cohort" "$client" "$model" "$codec" "$raw"
        bash "$panel/recipe/grade-wick.sh" "$panel" "$cohort" "$raw" "$grade"
        if [[ $arm != stock ]]; then
            bash "$panel/recipe/compare-wick.sh" "$out/grade/stock/$cohort" "$grade" "$out/comparison/$arm/$cohort-stock"
        fi
        if [[ $arm != stock && $arm != original ]]; then
            bash "$panel/recipe/compare-wick.sh" "$out/grade/original/$cohort" "$grade" "$out/comparison/$arm/$cohort-original"
        fi
        date -u +%FT%TZ > "$out/grade/$arm/$cohort-complete.utc"
    done
done
for contrast in legacy:legacy-admit whole:phased whole-admit:phased-admit whole:whole-admit phased:phased-admit; do
    off=${contrast%:*}
    on=${contrast#*:}
    if [[ ! -d "$out/grade/$off" || ! -d "$out/grade/$on" ]]; then continue; fi
    for cohort in held regress stops; do
        bash "$panel/recipe/compare-wick.sh" "$out/grade/$off/$cohort" "$out/grade/$on/$cohort" "$out/comparison/$on/$cohort-$off"
    done
    if [[ $on == "$off-admit" ]]; then
        jq -en --slurpfile off "$out/comparison/$off/held-stock/rows.json" \
            --slurpfile on "$out/comparison/$on/held-stock/rows.json" \
            -f "$recipe/admission-pairs.jq" > "$out/comparison/$on/held-admission-pairs.json"
    fi
done
date -u +%FT%TZ > "$out/complete.utc"

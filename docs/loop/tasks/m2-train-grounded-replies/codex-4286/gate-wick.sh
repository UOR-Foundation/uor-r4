#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick ]]
study=/mnt/plexpool/uor-r4-corpus/runs/20261126-codex-governor-noun-links
methods=$(cd "$(dirname "$0")" && pwd)
sha() { sha256sum "$1" | cut -d' ' -f1; }
score() {
    jq -ne --slurpfile reference "$1" --slurpfile rows "$2" \
        --arg reference_sha256 "$(sha "$1")" --arg endpoints_sha256 "$(sha "$2")" \
        -f "$methods/gate.jq"
}
case ${1:?finite or score} in
finite)
    out=${2:?new output directory}
    [[ $out == "$study"/gate-finite-v* ]]
    mkdir "$out"
    for part in reference pass fail damaged; do
        jq -nc --arg part "$part" -f "$methods/gate-fixture.jq" > "$out/$part.json"
    done
    for part in pass fail; do score "$out/reference.json" "$out/$part.json" > "$out/$part-result.json"; done
    jq -e '.pass and .gate.net_over_native==128 and .arms.correct_link.exact_pairs==128' "$out/pass-result.json" >/dev/null
    jq -e '(.pass|not) and .gate.net_over_native==0' "$out/fail-result.json" >/dev/null
    if score "$out/reference.json" "$out/damaged.json" > "$out/rejected.json" 2> "$out/error.txt"; then exit 1; fi
    grep -Fq 'byte/token disagreement' "$out/error.txt"
    ;;
score)
    reference=$(realpath "${2:?frozen panel reference}")
    rows=$(realpath "${3:?GPU endpoints}")
    out=${4:?new gate output directory}
    [[ $reference == "$study"/panel/* && $rows == "$study"/device/* && $out == "$study"/gate-v* ]]
    test "$(sha "$reference")" = "${5:?reference digest}"
    test "$(sha "$rows")" = "${6:?verified physical output digest}"
    mkdir "$out"
    score "$reference" "$rows" > "$out/summary.json"
    jq -e '.pass|type=="boolean"' "$out/summary.json" >/dev/null
    sha256sum "$methods/"{gate-wick.sh,gate.jq} "$reference" "$rows" > "$out/inputs.sha256"
    ;;
*) exit 64 ;;
esac
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS &&
    sha256sum --strict --quiet -c SHA256SUMS)

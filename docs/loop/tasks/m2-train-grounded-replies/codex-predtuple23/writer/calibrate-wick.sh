#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed scope gate writer}")
recipe=$(realpath "$(dirname "$0")")
binary="$writer/target/release/direct-retry-writer"
old="$prior/target/release/direct-retry-writer"
fixtures="$prior/calibration"
capture="$(dirname "$prior")/capture"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$fixtures" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
(cd "$capture" && sha256sum -c --quiet CAPTURE.sha256 INPUT.sha256)
artifact=$(awk 'NR == 3 { print $2 }' "$fixtures/inputs.sha256")
historical=$(awk 'NR == 4 { print $2 }' "$fixtures/inputs.sha256")
sidecar=$(awk 'NR == 8 { print $2 }' "$fixtures/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$old" "$artifact" "$historical" "$sidecar" "$fixtures/gate.json" \
    "$capture/conditions.json" "$capture/home-writer-input.json" "$recipe/verify-calibration.jq" > inputs.sha256

jq 'map(select((.qualifier_text // "") | test("^(Provided the completed opening|If the opening contains)"))) |
    group_by([(.qualifier_text | split(" ")[0]), .predicate_sentences, .requested_action, .position, .referent]) |
    map(.[0] | {id, predicate_sentences, requested_action, qualifier_text})' \
    "$capture/conditions.json" > cases.json
jq --slurpfile cases cases.json '
    ($cases[0] | map({key: .id, value: true}) | from_entries) as $ids |
    .rows |= map(select($ids[.id] // false)) |
    if (.rows | length) == ($ids | length) then . else error("fixture identity") end' \
    "$capture/home-writer-input.json" > historical-sample.json
jq -e 'length >= 12 and
    ([.[].predicate_sentences] | unique) == [2,3] and
    ([.[].requested_action] | unique) == ["no-repeat","repeat"]' cases.json > cases.check

run() {
    local executable=$1 output=$2 mode=$3 input=$4
    "$executable" "$artifact" "$mode" both "$input" > "$output.json" 2> "$output.stderr"
    test ! -s "$output.stderr"
}

for mode in pending-scope-gate pending-scope-permit pending-scope-withhold; do
    run "$old" "four-before-$mode" "$mode" "$historical"
    run "$binary" "four-after-$mode" "$mode" "$historical"
    cmp "four-before-$mode.json" "four-after-$mode.json"
    printf '%s: byte-identical\n' "$mode"
done > baseline-parity.check
cmp four-after-pending-scope-gate.json "$fixtures/gate.json"
run "$old" sample-before pending-scope-gate historical-sample.json
run "$binary" sample-after pending-scope-gate historical-sample.json
cmp sample-before.json sample-after.json

modes=(pending-opening-tuple pending-opening-eq-1 pending-opening-eq-2 pending-opening-eq-3 pending-opening-ge-1 pending-opening-ge-2 pending-opening-ge-3)
jq '.rows |= (to_entries | map(.key as $i | .value | .id = ("unrelated-" + ($i | tostring))))' \
    historical-sample.json > alternate-row-ids.json
for mode in "${modes[@]}"; do
    run "$binary" "$mode" "$mode" historical-sample.json
    run "$binary" "$mode-alternate" "$mode" alternate-row-ids.json
    jq -e -s '(.[0] | map(.id)) != (.[1] | map(.id)) and
        (.[0] | map(del(.id))) == (.[1] | map(del(.id)))' \
        "$mode.json" "$mode-alternate.json" > "$mode-identity.check"
    if "$binary" "$artifact" "$mode" both "$historical" "$sidecar" \
        > "$mode-address.stdout" 2> "$mode-address.stderr"; then
        exit 1
    fi
    test ! -s "$mode-address.stdout"
    rg -q 'pending clause spans require pending-scope-job' "$mode-address.stderr"
done
jq -e -s --slurpfile cases cases.json -f "$recipe/verify-calibration.jq" \
    sample-after.json "${modes[@]/%/.json}" > tuple-replay.json
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check ./*.stdout > calibration.sha256
sha256sum -c --quiet calibration.sha256 inputs.sha256

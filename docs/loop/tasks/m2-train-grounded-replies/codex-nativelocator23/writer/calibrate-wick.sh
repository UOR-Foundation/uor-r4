#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built content locator writer directory}")
prior=$(realpath "${2:?sealed clause-span writer directory}")
binary="$writer/target/release/direct-retry-writer"
old="$prior/target/release/direct-retry-writer"
fixtures="$prior/calibration"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$fixtures" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 3 { print $2 }' "$fixtures/inputs.sha256")

mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$old" "$artifact" "$fixtures/old-input.json" \
    "$fixtures/native.jsonl" "$fixtures/earlier.jsonl" "$fixtures/native.json" \
    "$fixtures/addressed-native.json" "$fixtures/addressed-earlier.json" > inputs.sha256

run() {
    local executable=$1 output=$2 policy=$3
    shift 3
    "$executable" "$artifact" "$policy" both "$fixtures/old-input.json" "$@" \
        > "$output.json" 2> "$output.stderr"
    test ! -s "$output.stderr"
}

# Reuse the predecessor's four existing integer prompts for the entire legacy CLI.
usage_status=0
"$old" > old-usage.stdout 2> old-usage.stderr || usage_status=$?
test "$usage_status" -ne 0
test ! -s old-usage.stdout
sed -n 's/.*ARTIFACT \([^ ]*\) baseline|form|advance|both.*/\1/p' old-usage.stderr \
    | tr '|' '\n' > legacy-modes.txt
test "$(wc -l < legacy-modes.txt)" -eq 46
while IFS= read -r policy; do
    output="legacy-$policy"
    run "$old" "$output-predecessor" "$policy"
    run "$binary" "$output-candidate" "$policy"
    cmp "$output-predecessor.json" "$output-candidate.json"
    printf '%s\n' "$policy"
done < legacy-modes.txt > legacy-replay.check
cmp legacy-modes.txt legacy-replay.check
cmp legacy-pending-scope-job-candidate.json "$fixtures/native.json"

for span in native earlier; do
    run "$binary" "addressed-$span" pending-scope-job "$fixtures/$span.jsonl"
    cmp "addressed-$span.json" "$fixtures/addressed-$span.json"
done > addressed-replay.check

run "$binary" content pending-content
jq -e -s '
    def inference: .role_handoff.pending_action.reader_inference;
    def locator_receipt: inference | .locator;
    def candidate_passes: .[] | (.baseline, .control) | .passes[]?;
    .[0] as $content | .[1] as $positional |
    ($content | length) == 4 and
    ($positional | length) == 4 and
    all($content | candidate_passes;
        (locator_receipt | .status == "unique_action" and .conflict == false) and
        (inference as $reader | locator_receipt as $loc |
            $loc.selected_span == [$reader.clause.token_offsets[0], ($reader.clause.token_offsets[-1] + 1)] and
            ([$loc.candidates[] | select(.admission == "admitted") | [.span, .bit]] ==
             [[$loc.selected_span, $reader.bit]]))) and
    ($content | walk(if type == "object" then del(.locator) else . end)) == $positional
' content.json addressed-native.json > content-replay.check

reject_status=0
"$binary" "$artifact" pending-content both "$fixtures/old-input.json" "$fixtures/native.jsonl" \
    > content-address.stdout 2> content-address.stderr || reject_status=$?
test "$reject_status" -ne 0
test ! -s content-address.stdout
rg -q 'pending clause spans require pending-scope-job' content-address.stderr
sha256sum inputs.sha256 ./*.json ./*.stdout ./*.stderr ./*.check legacy-modes.txt > calibration.sha256
sha256sum -c --quiet calibration.sha256

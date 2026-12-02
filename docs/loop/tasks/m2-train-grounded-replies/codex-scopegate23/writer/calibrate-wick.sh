#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed native locator writer}")
binary="$writer/target/release/direct-retry-writer"
old="$prior/target/release/direct-retry-writer"
fixtures="$prior/calibration"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$fixtures" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 3 { print $2 }' "$fixtures/inputs.sha256")
historical=$(awk 'NR == 4 { print $2 }' "$fixtures/inputs.sha256")
address_fixture=$(dirname "$historical")

mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$old" "$artifact" "$historical" "$fixtures/content.json" \
  "$fixtures/addressed-native.json" "$fixtures/addressed-earlier.json" \
  "$address_fixture/native.jsonl" "$address_fixture/earlier.jsonl" "$fixtures/legacy-modes.txt" > inputs.sha256

run() {
    local executable=$1 output=$2 policy=$3
    shift 3
    "$executable" "$artifact" "$policy" both "$historical" "$@" \
        > "$output.json" 2> "$output.stderr"
    test ! -s "$output.stderr"
}

while IFS= read -r policy; do
    run "$old" "legacy-$policy-predecessor" "$policy"
    run "$binary" "legacy-$policy-candidate" "$policy"
    cmp "legacy-$policy-predecessor.json" "legacy-$policy-candidate.json"
    printf '%s\n' "$policy"
done < "$fixtures/legacy-modes.txt" > legacy-replay.check
cmp "$fixtures/legacy-modes.txt" legacy-replay.check
test "$(wc -l < legacy-replay.check)" -eq 46
run "$old" native-before pending-content
run "$binary" native-retained pending-content
cmp native-before.json native-retained.json
cmp native-retained.json "$fixtures/content.json"

for span in native earlier; do
    run "$binary" "addressed-$span" pending-scope-job "$address_fixture/$span.jsonl"
    cmp "addressed-$span.json" "$fixtures/addressed-$span.json"
done > addressed-replay.check

for mode in gate permit withhold; do
    run "$binary" "$mode" "pending-scope-$mode"
    if "$binary" "$artifact" "pending-scope-$mode" both "$historical" "$address_fixture/native.jsonl" \
        > "$mode-address.stdout" 2> "$mode-address.stderr"; then
        exit 1
    fi
    test ! -s "$mode-address.stdout"
    rg -q 'pending clause spans require pending-scope-job' "$mode-address.stderr"
done
jq -e -s -f "$writer/verify-calibration.jq" \
  native-before.json gate.json permit.json withhold.json > scope-replay.check
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check ./*.stdout > calibration.sha256
sha256sum -c --quiet calibration.sha256 inputs.sha256

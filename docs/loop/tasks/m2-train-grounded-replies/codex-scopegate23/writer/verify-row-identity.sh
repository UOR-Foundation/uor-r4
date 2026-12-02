#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed native locator writer}")
fixtures="$prior/calibration"
artifact=$(awk 'NR == 3 { print $2 }' "$fixtures/inputs.sha256")
input=$(awk 'NR == 4 { print $2 }' "$fixtures/inputs.sha256")
binary="$writer/target/release/direct-retry-writer"
(cd "$fixtures" && sha256sum -c --quiet inputs.sha256)
mkdir "$writer/identity"
cd "$writer/identity"
jq '.rows |= (to_entries | map(.key as $i | .value | .id = ("unrelated-" + ($i | tostring))))' \
    "$input" > alternate-row-ids.json
sha256sum "$artifact" "$input" "$binary" > inputs.sha256
for mode in pending-scope-gate pending-scope-permit pending-scope-withhold; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode-ordinary.json"
    "$binary" "$artifact" "$mode" both alternate-row-ids.json > "$mode-alternate.json"
    jq -e -s '(.[0] | map(.id)) != (.[1] | map(.id)) and
      (.[0] | map(del(.id))) == (.[1] | map(del(.id)))' \
        "$mode-ordinary.json" "$mode-alternate.json" > "$mode.check"
done
sha256sum inputs.sha256 ./*.json ./*.check > identity.sha256
sha256sum -c --quiet identity.sha256 inputs.sha256

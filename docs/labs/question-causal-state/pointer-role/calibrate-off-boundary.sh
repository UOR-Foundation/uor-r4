#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed form-order run root}")
out="$writer/off-boundary"
d11=$(awk 'NR == 2 {print $2}' "$prior/capture/frozen-inputs.sha256")
source="$prior/capture/home-writer-input.json"
new="$writer/target/release/role-writer"
mkdir "$out"
cd "$out"
# Reuse one historical ordinary token stream with only the home-form role
# selected, removing the supplied job and home entry addresses.
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]' \
  "$source" > input.json
sha256sum "$d11" "$new" "$source" input.json > inputs.sha256
for state in nothing home; do
  for arm in native block assistant; do
    "$new" "$d11" "$state" "$arm" input.json > "$state-$arm.json" 2> "$state-$arm.stderr"
    jq -e 'length == 1 and
      (.[0].baseline.passes as $p | ($p|length)>0 and
       all($p[]; (.reply|length)>0 and .form_order.event == null))' "$state-$arm.json"
    jq 'map(.baseline.passes[] |= del(.form_order))' "$state-$arm.json" > "$state-$arm-clean.json"
  done
  cmp "$state-native-clean.json" "$state-block-clean.json"
  cmp "$state-native-clean.json" "$state-assistant-clean.json"
done
sha256sum inputs.sha256 ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256

#!/usr/bin/env bash
set -euo pipefail
cd "$1"
[[ $(cat phase.exit) == 0 ]]
sha256sum --strict --status -c RESULT_SHA256
(cd inputs && sha256sum --strict --status -c members.sha256 && sha256sum --strict --status -c ../rank-pins.sha256)
cd measured
sha256sum --strict --status -c COMPLETE
sha256sum --strict --status -c members.sha256
cmp GO.json ../rank-go.json
device=$(awk -F, '{gsub(/^ +| +$/,"",$2);print $2}' device.csv)
[[ $device == "$(jq -er .gpu_uuid GO.json)" ]]
for arm in frozen aligned exchanged; do
  jq -se --arg arm "$arm" --arg h "$(jq -er --arg arm "$arm" '.gates[$arm]' ../inputs/fit.json)" '
      length==287 and ([.[].case_id]|unique|length)==287 and (map(.candidate_count)|add)==37624 and
      all(.[];.arm==$arm and .read_sha256==$h and .candidate_count==(.candidates|length))' "$arm.jsonl" >/dev/null
done
echo 'pass: released device, all raw members, three heads, 861 outputs, 112872 source distances'

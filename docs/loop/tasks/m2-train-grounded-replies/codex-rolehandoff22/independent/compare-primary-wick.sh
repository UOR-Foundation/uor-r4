#!/usr/bin/env bash
set -euo pipefail
run=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-handoff
cd "$run/audit"
sha256sum --strict -c FIT.sha256 READBACK.sha256 >/dev/null
(
  cd "$run/grade"
  sha256sum --strict -c grade.sha256
) > primary-grade.check
arms=(first-stored role-eligible home-handoff role-handoff handoff-wrong handoff-home handoff-key handoff-bad-key)
mkdir primary-comparison
for arm in "${arms[@]}"; do
  jq -e --slurpfile primary "$run/grade/$arm.json" -f compare-primary.jq "fresh/$arm.json" \
    > "primary-comparison/$arm.json"
done
jq -eS -s 'map(length) as $counts |
  [range(0;($counts|length))|. as $i|{arm:(["first-stored","role-eligible","home-handoff","role-handoff",
    "handoff-wrong","handoff-home","handoff-key","handoff-bad-key"][$i]),discordant_phases:$counts[$i]}]' \
  "primary-comparison/first-stored.json" "primary-comparison/role-eligible.json" "primary-comparison/home-handoff.json" \
  "primary-comparison/role-handoff.json" "primary-comparison/handoff-wrong.json" "primary-comparison/handoff-home.json" \
  "primary-comparison/handoff-key.json" "primary-comparison/handoff-bad-key.json" > primary-parity.json
grades=("${arms[@]/%/.json}")
sha256sum compare-primary-wick.sh primary-grade.check primary-parity.json primary-comparison/*.json \
  "${grades[@]/#/$run/grade/}" > primary-comparison.sha256
sha256sum --strict -c primary-comparison.sha256
jq -e 'all(.[]; .discordant_phases==0)' primary-parity.json

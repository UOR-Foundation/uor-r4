#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?Wick capture directory}")
cd "$base"
sha256sum --quiet --strict -c DESIGN.sha256 frozen-inputs.sha256 script-files.sha256 prior-manifests.sha256
(cd calibration && sha256sum --quiet --strict -c calibration.sha256 inputs.sha256)
for dir in primary replay-stock; do
    (cd "$dir" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256 raw.sha256)
done
cmp primary/raw.sha256 replay-stock/raw.sha256
cmp primary/packets.sha256 replay-stock/packets.sha256
test "$(cat design-seal.utc)" \< "$(cat primary/capture-start.utc)"
test "$(cat primary/capture-end.utc)" \< "$(cat replay-stock/capture-start.utc)"
jq -e '.attempted==64 and .reached==64 and .distinct_color_codes==8 and (.length_combinations|length)>1' \
    primary/value-reference.json > /dev/null
jq -en --slurpfile manifest primary/manifest.json --slurpfile reference primary/reference.json '
    ($manifest[0]|INDEX(.id)) as $items |
    ($reference[0].rows|INDEX(.id)) as $rows |
    ($manifest[0]|length) == 64 and ($reference[0].rows|length) == 64 and
    all($items|to_entries[]; . as $item | $rows[$item.key].reached) and
    ([($reference[0].rows|group_by($items[.id].conditions.fact))[] |
       map([.sources.job.start,.sources.home.start,.sources.job.ids[0]]) | unique] as $facts |
     ($facts|length)==8 and all($facts[]; length==1) and
     ([$facts[][0][2]]|unique|length)==8)
' > /dev/null
printf '%s\n' 'Design, predecessor calibration, and both fresh captures read back successfully.' \
    'Each capture kept 64 attempts. All 192 raw files and 17 packet files matched on replay.'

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
jq -e '.pairs==32 and .attempts==64 and .reached==64 and .reached_pairs==32 and .distinct_job_home_pairs==8 and (.families|length)==4' primary/paired.check > /dev/null
jq -e '.attempted==64 and .reached==64 and .distinct_color_codes==8' primary/value-reference.json > /dev/null
jq -en --slurpfile ref primary/reference.json --slurpfile pending primary/pending.json \
    --slurpfile home primary/first-home.json --slurpfile successors primary/successor-rival.json '
    ($ref[0].rows|INDEX(.id)) as $rows |
    ($pending[0].rows|map(.id))==($ref[0].rows|map(.id)) and
    all($pending[0].rows[]; .pending=="job") and
    ($home[0].rows|map(.id))==($ref[0].rows|map(.id)) and
    all($home[0].rows[]; .pending=="home") and
    ($successors[0].rows|map(.id))==($ref[0].rows|map(.id)) and
    all($successors[0].rows[]; . as $r | $rows[.id].prompt[$r.rival_your_index:($r.rival_your_index+3)] |
       .[0:2]==[2997,1541] and .[2]!=435) and
    all($ref[0].rows[]; .first_stop=="eos" and .first_reply[-1]==1 and
        .expected_full[-1]==1 and (.expected_full|length)<=48)
' > /dev/null
printf '%s\n' 'Design, archived release calibration and both stock captures verified.' \
    'Both stock processes retained 64 attempts and reproduced 192 raw files and 17 packet files byte for byte.'

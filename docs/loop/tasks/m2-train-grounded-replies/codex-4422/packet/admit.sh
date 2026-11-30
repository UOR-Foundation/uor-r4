#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
test "$(hostname -s)" = wick
test ! -e members.sha256
packet=$(realpath "${1:?packet}")
client=$(realpath "${2:?ordinary client}")
client_sha=${3:?ordinary client digest}
root=/mnt/plexpool/uor-r4-corpus/runs
tokenizer=$root/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json
interval=$root/codex-learned-end-client.GAKeBqqx/geometry.end
packet_sha=bc76bc495704b4acb954d0aa13aec64b5ddaeb6247e6df7f8f594c2fa51e5a76
printf '%s  %s\n' "$client_sha" "$client" "$packet_sha" "$packet/members.sha256" \
  a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
  476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7 "$interval" > origin.sha256
sha256sum --strict --status -c origin.sha256
(cd "$packet"; sha256sum --strict --status -c members.sha256)
"$client" --p4-question-span-features "$packet/train-input.jsonl" --tokenizer "$tokenizer" \
  --p4-extract-interval "$interval" > train.features.raw.jsonl 2> feature.stderr
jq -n --slurpfile features train.features.raw.jsonl --slurpfile gold "$packet/train-gold.jsonl" \
  -f eligible.jq > eligibility.private.json
jq -e '[.[] | select(.restrictions|length==0) | .first,.second] | if length>=2 then . else error("empty matched fit") end' \
  eligibility.private.json > admitted-ids.private.json
for name in features gold input; do
    if [[ $name == features ]]; then source=train.features.raw.jsonl; else source="$packet/train-$name.jsonl"; fi
    jq -c --slurpfile chosen admitted-ids.private.json 'select(.case_id as $id|$chosen[0]|index($id))' \
      "$source" > "train.$name.jsonl"
done
# Fixed label-blind CPU/GPU comparison draws the first four native openings in TRAIN order.
head -n 4 train.features.jsonl > fixture.features.jsonl
jq -n --slurpfile train train.input.jsonl --slurpfile fixture fixture.features.jsonl '
    [$fixture[].case_id] as $ids | $train[]|select(.case_id as $id|$ids|index($id))' -c > fixture.input.jsonl
jq -c '{raw_pairs:length,admitted_pairs:([.[]|select(.restrictions==[])]|length),
    admitted_mixed_pairs:([.[]|select(.restrictions==[] and .supported==1)]|length),
    exclusions_by_observed_reason:([.[]|.restrictions[]]|group_by(.)|map({(.[0]):length})|add//{})}' \
  eligibility.private.json > eligible.json
sha256sum admit.sh eligible.jq origin.sha256 train.features.raw.jsonl feature.stderr eligibility.private.json \
  admitted-ids.private.json train.{features,gold,input}.jsonl fixture.{features,input}.jsonl eligible.json > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 train.features.jsonl train.gold.jsonl fixture.features.jsonl
cat eligible.json

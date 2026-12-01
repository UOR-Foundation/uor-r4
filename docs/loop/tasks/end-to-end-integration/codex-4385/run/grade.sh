#!/usr/bin/env bash
# Deterministic address grading after the physical fit and cold inference process exit.
set -euo pipefail
[[ $# == 6 ]] || { echo 'usage: grade.sh RETURNED_PHASE VERIFIED_4383_PACKET HISTORICAL_RANKS GRADER FRESH_OUTPUT UNIT_DIR' >&2; exit 64; }
phase=$(realpath -e "$1")
old=$(realpath -e "$2")
historical=$(realpath -e "$3")
grader=$(realpath -e "$4")
out=$(realpath -m "$5")
unit=$(realpath -e "$6")
[[ $(cat "$phase/phase.exit") == 0 ]]
(cd "$phase" && sha256sum --strict --status -c RESULT_SHA256)
(cd "$phase/inputs" && sha256sum --strict --status -c members.sha256 && sha256sum --strict --status -c "$unit/evidence/fit-pins.sha256")
(cd "$old" && sha256sum --strict --status -c packet.sha256)
measured="$phase/measured"
(cd "$measured" && sha256sum --strict --status -c COMPLETE && sha256sum --strict --status -c members.sha256)
(cd "$measured/stock" && sha256sum --strict --status -c "$unit/evidence/stock.sha256")
cmp "$unit/GO.json" "$measured/GO.json"
cmp "$unit/GO.json" "$phase/rank-go.json"
actual_uuid=$(awk -F, '{gsub(/^ +| +$/,"",$2);print $2}' "$measured/device.csv")
jq -e --arg uuid "$actual_uuid" --arg script "$(sha256sum "$phase/device.sh" | cut -d' ' -f1)" \
    --arg members "$(sha256sum "$phase/inputs/members.sha256" | cut -d' ' -f1)" \
    '.unit==4385 and .decision=="paired-credit-train-only" and .gpu_uuid==$uuid and .script_sha256==$script and .members_sha256==$members' "$measured/GO.json" >/dev/null
cmp "$phase/inputs/fit-schedule.jsonl" "$old/fit-schedule.jsonl"
mkdir "$out"
mkdir "$out/packet"
fit="$measured/partner/fitted"
cp "$fit/fit.json" "$fit/fit-steps.jsonl" "$out/packet/"
cp "$phase/inputs/fit-schedule.jsonl" "$out/packet/schedule.jsonl"
cat "$measured/partner/"{aligned,exchanged}.ranks.jsonl > "$out/packet/ranks.jsonl"
cat "$measured/partner/"{aligned,exchanged}.jsonl > "$out/packet/predictions.jsonl"
(cd "$out/packet" && sha256sum fit.json fit-steps.jsonl schedule.jsonl ranks.jsonl predictions.jsonl > packet.sha256)
"$grader" "$old" "$historical" "$out/packet" "$(sha256sum "$out/packet/packet.sha256" | cut -d' ' -f1)" "$out/graded"

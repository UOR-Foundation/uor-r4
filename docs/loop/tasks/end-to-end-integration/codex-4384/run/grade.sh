#!/usr/bin/env bash
# Evidence-only host grading after completion on the physical device.
set -euo pipefail
[[ $# == 4 ]] || { echo 'usage: grade.sh RETURNED_PHASE VERIFIED_4383_PACKET GRADER FRESH_DIR' >&2; exit 64; }
unit=$(cd "$(dirname "$0")/.." && pwd)
phase=$(realpath -e "$1")
packet=$(realpath -e "$2")
grader=$(realpath -e "$3")
out=$(realpath -m "$4")
bash "$unit/run/check-return.sh" "$phase"
(cd "$packet" && sha256sum --strict --status -c packet.sha256)
mkdir "$out"
cat "$phase/measured"/{frozen,aligned,exchanged}.jsonl > "$out/ranks.jsonl"
pin=$(sha256sum "$out/ranks.jsonl" | cut -d' ' -f1)
"$grader" "$packet" "$out/ranks.jsonl" "$pin" "$out/graded"
jq -ne --slurpfile inputs "$packet/intake-fit/fit-inputs.jsonl" --slurpfile schedule "$packet/fit-schedule.jsonl" \
    --slurpfile steps "$packet/fit/fitted/fit-steps.jsonl" -f "$unit/credit.jq" > "$out/credit.json"
cmp "$out/credit.json" "$unit/evidence/credit.json"

#!/usr/bin/env bash
# Rejoin cold predictions to grade-only annotations after all arms have exited.
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: grade-fit.sh RETURNED_PHASE INTAKE_ROOT FRESH_OUTPUT' >&2; exit 64; }
unit=$(cd "$(dirname "$0")/.." && pwd)
phase=$(realpath -e "$1")
intake=$(realpath -e "$2")
out=$(realpath -m "$3")
[[ $(cat "$phase/phase.exit") == 0 ]]
(cd "$phase" && sha256sum --strict --status -c RESULT_SHA256)
(cd "$phase/measured" && sha256sum --strict --status -c COMPLETE && sha256sum --strict --status -c members.sha256)
(cd "$phase/fit-inputs" && sha256sum --strict --status -c "$unit/evidence/fit-pins.sha256" && sha256sum --strict --status -c members.sha256)
for section in grade freeze; do
    pins=$unit/evidence/intake-$section.json
    # Restrict the post-score verifier to FIT records; the reserve stays sealed.
    (cd "$intake/$section" && jq -r '.members|to_entries[]|select(.key|startswith("internal-reserve")|not)|"\(.value)  \(.key)"' "$pins" | sha256sum --strict --status -c -)
done
mkdir "$out"
cd "$phase/measured"
manifest=fitted/fit.json
for arm in frozen aligned exchanged; do
    jq -es --arg arm "$arm" --slurpfile fit "$manifest" '
       length==287 and all(.[]; .arm==$arm and .model_sha256==$fit[0].model_sha256 and
       .read_sha256==$fit[0].gates[$arm])' "$arm.jsonl" >/dev/null
done
cat frozen.jsonl aligned.jsonl exchanged.jsonl > "$out/predictions.jsonl"
jq -ne --slurpfile pairs "$intake/grade/fit-rows.jsonl" --slurpfile truth "$intake/grade/questions.jsonl" \
    --slurpfile inputs "$intake/freeze/fit-inputs.jsonl" --slurpfile pred "$out/predictions.jsonl" \
    -f "$unit/score/score.jq" > "$out/source-starts.json"
jq -ne --argjson manifest "$(cat "$manifest")" --slurpfile schedule "$phase/fit-inputs/fit-schedule.jsonl" \
    --slurpfile steps fitted/fit-steps.jsonl -f "$unit/score/updates.jq" > "$out/updates.json"

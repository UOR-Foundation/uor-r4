#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?run root}")
cd "$run/fallback-audit"
case "${2:?historical or fresh}" in
  historical)
    mode=historical
    corpus="$(dirname "$run")/20261121-codex-key-swap/capture"
    refs="$(dirname "$run")/20261121-codex-key-swap/audit/reference.json"
    raw="$run/writer/calibration"
    ;;
  fresh)
    mode=fresh
    corpus="$run/capture"
    refs="$run/audit/reference-final.json"
    raw="$run/results"
    (cd "$raw" && sha256sum -c raw.sha256) > fresh-raw.check
    (cd "$run" && sha256sum -c audit/reference-final.sha256) > fresh-references.check
    ;;
  *) exit 2 ;;
esac
mkdir "$mode"
(cd "$corpus" && sha256sum -c PRESEAL.sha256 && sha256sum -c CAPTURE.sha256 && sha256sum -c GRADING-INPUTS.sha256) > "$mode/capture.check"
artifact=$(awk 'NR == 2 {print $2}' "$corpus/frozen-inputs.sha256")
date -u +%FT%T.%NZ > "$mode/start.utc"
for arm in native next; do
  for intent in stop continue; do
    state=nothing
    [[ $intent != continue ]] || state=home
    if [[ $mode = fresh ]]; then
      trace="$raw/$arm-$state.json"
    else
      trace="$raw/$state-$arm.json"
    fi
    jq -e --arg intent "$intent" --slurpfile refs "$refs" --slurpfile inputs "$corpus/home-writer-input.json" \
      --slurpfile opens "$corpus/expected-first-assistant-openers.json" --slurpfile homes "$corpus/home-source-spans.json" \
      --slurpfile manifest "$corpus/manifest.json" -f prepare.jq "$trace" > "$mode/$arm-$intent.input.json"
    target/release/assistant-next-fallback "$artifact" "$mode/$arm-$intent.input.json" > "$mode/$arm-$intent.audit.json"
    sha256sum "$trace" "$mode/$arm-$intent.input.json" "$mode/$arm-$intent.audit.json" >> "$mode/inputs.sha256"
  done
  jq -se 'add | select(length == 128)' "$mode/$arm-stop.audit.json" "$mode/$arm-continue.audit.json" > "$mode/$arm.audit.json"
  jq -e -f summary.jq "$mode/$arm.audit.json" > "$mode/$arm.summary.json"
done
sha256sum "$artifact" "$refs" "$corpus/"{manifest.json,home-writer-input.json,home-source-spans.json,expected-first-assistant-openers.json} >> "$mode/inputs.sha256"
date -u +%FT%T.%NZ > "$mode/end.utc"

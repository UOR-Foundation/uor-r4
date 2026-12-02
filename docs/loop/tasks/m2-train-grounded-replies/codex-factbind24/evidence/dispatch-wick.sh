#!/usr/bin/env bash
# Factorial and true text-client collection after the independent predispatch seal.
set -euo pipefail
r=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?new output root}")
old=$(dirname "$r")/20261124-codex-preemit
d11=$(awk 'NR==2{print $2}' "$old/capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3{print $2}' "$old/capture/frozen-inputs.sha256")
batch="$r/writer/target/release/factbind-batch"
client="$r/writer/target/release/uor-chat"
export UOR_FACT_READER="$r/reader/bin/native-fact-reader"
(cd "$r/grade" && sha256sum --strict --quiet -c FIT.sha256 preflight-pins.sha256)
mkdir "$out"
sha256sum "$r/grade/FIT.sha256" "$r/grade/preflight-pins.sha256" > "$out/seal.sha256"
for cohort in primary bridge; do
  c="$r/capture"
  if [[ $cohort == bridge ]]; then
    c="$c/bridge"
    if [[ ! -f "$c/reference.json" ]]; then continue; fi
  fi
  dst="$out/$cohort"
  mkdir -p "$dst/client" "$dst/client-stderr"
  for arm in ss si is ii; do
    extra=()
    case "$arm" in
      ss) extra=("$c/roles.json" "$c/spans.json");;
      si) extra=("$c/roles.json");;
      is) extra=("$c/spans.json");;
    esac
    date -u +%FT%T.%NZ > "$dst/$arm.start.utc"
    "$batch" "$d11" "$arm" "$c/blind.json" "${extra[@]}" > "$dst/$arm.json" 2> "$dst/$arm.stderr"
    date -u +%FT%T.%NZ > "$dst/$arm.end.utc"
    jq -en --slurpfile a "$dst/$arm.json" --slurpfile b "$c/blind.json" \
      '($a[0].rows|map(.id))==($b[0].rows|map(.id))' >/dev/null
  done
  date -u +%FT%T.%NZ > "$dst/client.start.utc"
  # The client reads user text on stdin, so it cannot use the capture filename or
  # associated case key. The outer runner retains case identity for scoring.
  for script in "$c"/scripts/*.json; do
    id=$(basename "$script" .json)
    "$client" --discrete "$d11" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 --script /dev/stdin \
      < "$script" > "$dst/client/$id.json" 2> "$dst/client-stderr/$id.stderr"
  done
  date -u +%FT%T.%NZ > "$dst/client.end.utc"
  (cd "$dst" && sha256sum {ss,si,is,ii}.json client/*.json > raw.sha256 && sha256sum --strict --quiet -c raw.sha256)
done

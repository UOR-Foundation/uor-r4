#!/usr/bin/env bash
# One isolated lane. Detached FIT digest comes from the independent reviewer.
set -euo pipefail
r=$(realpath "${1:?Wick run}")
lane=${2:?statement or release}
out=$(realpath -m "${3:?new results directory}")
detached=${4:?detached FIT manifest digest}
case "$lane" in statement|release) ;; *) exit 2;; esac
f="$r/verification/$lane"
(cd "$f" && echo "$detached  FIT.sha256" | sha256sum --quiet --strict -c - && sha256sum --quiet --strict -c FIT.sha256 pins.sha256)
prev="$(dirname "$r")/20261124-codex-factbind"
c="$r/capture/$lane"
d11=$(awk 'NR==2{print $2}' "$r/capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3{print $2}' "$r/capture/frozen-inputs.sha256")
batch="$prev/writer/target/release/factbind-batch"
client="$prev/writer/target/release/uor-chat"
export UOR_FACT_READER="$prev/reader/bin/native-fact-reader"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$f"/{FIT,pins}.sha256 > "$out/input-seal.sha256"
run_arm() {
  local a=$1
  shift
  date -u +%FT%T.%NZ > "$out/$a.start.utc"
  "$@" > "$out/$a.json" 2> "$out/$a.stderr"
  jq -en --slurpfile a "$out/$a.json" --slurpfile b "$c/blind.json" '($a[0].rows|map(.id))==($b[0].rows|map(.id))' >/dev/null
  date -u +%FT%T.%NZ > "$out/$a.end.utc"
}
ordinary() {
  local arm=$1 script id
  mkdir "$out/$arm-client" "$out/$arm-stderr"
  for script in "$c"/scripts/*.json; do
    id=$(basename "$script" .json)
    "$client" --discrete "$d11" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 --script /dev/stdin \
      < "$script" > "$out/$arm-client/$id.json" 2> "$out/$arm-stderr/$id.stderr"
  done
}
if [[ $lane == statement ]]; then
  run_arm baseline "$batch" "$d11" ii "$c/blind.json"
  run_arm supplied "$batch" "$d11" is "$c/blind.json" "$c/spans.json"
  run_arm rival "$batch" "$d11" is "$c/blind.json" "$c/ctrl-spans.json"
  # Stdin user text is the only per-conversation input to the ordinary client.
  ordinary baseline &
  opid=$!
  export UOR_FACT_READER="$r/statement/bin/native-statement-reader"
  run_arm candidate "$batch" "$d11" ii "$c/blind.json"
  ordinary candidate
  wait "$opid"
  (cd "$out" && sha256sum {baseline,candidate,supplied,rival}.json {baseline,candidate}-client/*.json > raw.sha256)
else
  ctl="$r/release/target/release/statement-release"
  run_arm predecessor "$batch" "$d11" is "$c/blind.json" "$c/spans.json"
  run_arm native "$ctl" "$d11" native "$c/blind.json" "$c/spans.json"
  run_arm correct "$ctl" "$d11" selected "$c/blind.json" "$c/spans.json" "$c/pending.json"
  run_arm swapped "$ctl" "$d11" selected "$c/blind.json" "$c/spans.json" "$c/pending-swapped.json"
  if [[ -s "$r/release/donors.json" ]]; then
    run_arm donor-correct "$ctl" "$d11" donor "$c/blind.json" "$c/spans.json" "$c/pending.json" "$r/release/donors.json"
    run_arm donor-swapped "$ctl" "$d11" donor "$c/blind.json" "$c/spans.json" "$c/pending-swapped.json" "$r/release/donors.json"
  fi
  (cd "$out" && sha256sum *.json > raw.sha256)
fi
(cd "$out" && sha256sum --quiet --strict -c raw.sha256)
date -u +%FT%T.%NZ > "$out/end.utc"

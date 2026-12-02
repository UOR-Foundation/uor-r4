#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
out=$(realpath -m "${2:?new output directory}")
fit=${3:?detached FIT digest}
(cd "$r/grade" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
prior="$(dirname "$r")/20261124-codex-stmtrelease"
fb="$(dirname "$r")/20261124-codex-factbind"
c="$r/capture/v2/primary"
old="$prior/release/target/release/statement-release"
ctl="$r/writer/target/release/statement-release"
d11=$(awk 'NR==2{print $2}' "$prior/capture/frozen-inputs.sha256")
export UOR_FACT_READER="$fb/reader/bin/native-fact-reader"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$r/grade/FIT.sha256" "$old" "$ctl" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
run() {
  local arm=$1
  shift
  "$@" > "$out/$arm.json" 2> "$out/$arm.stderr"
  jq -en --slurpfile a "$out/$arm.json" --slurpfile b "$c/blind.json" \
    '($a[0].rows|map(.id))==($b[0].rows|map(.id))' > /dev/null
}
run predecessor "$old" "$d11" selected "$c/blind.json" "$c/spans.json" "$c/first-home.json"
run native "$ctl" "$d11" native "$c/blind.json" "$c/spans.json" "$c/first-home.json"
for arm in correct swapped; do
  state="$c/pending.json"
  if [[ $arm == swapped ]]; then state="$c/pending-swapped.json"; fi
  run "$arm" "$ctl" "$d11" controlled "$c/blind.json" "$c/spans.json" "$c/first-home.json" "$state"
done
(cd "$out" && sha256sum predecessor.json native.json correct.json swapped.json > raw.sha256 && sha256sum --strict --quiet -c raw.sha256)
date -u +%FT%T.%NZ > "$out/end.utc"

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new output directory}")
fit=${3:?detached FIT digest}
(cd "$r/grade" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
p="$(dirname "$r")/20261124-codex-jobopener"
c="$r/capture/primary"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$p/results/runtime.sha256")
export UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$p/results/runtime.sha256")
old="$p/writer/target/release/statement-release"
new="$r/writer/target/release/statement-release"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$r/grade/FIT.sha256" "$old" "$new" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
common=("$c/blind.json" "$c/spans.json" "$c/first-home.json" "$c/pending.json" "$c/rival.json")
run_arm() {
  local arm=$1
  shift
  "$@" > "$out/$arm.json" 2> "$out/$arm.stderr"
  jq -en --slurpfile writer "$out/$arm.json" --slurpfile input "$c/blind.json" \
    '($writer[0].rows|map(.id))==($input[0].rows|map(.id))' >/dev/null
}
run_arm predecessor "$old" "$d11" job-authenticated "${common[@]}"
for arm in native authenticated wrong-address; do
  run_arm "$arm" "$new" "$d11" "next-$arm" "${common[@]}" "$c/successor-rival.json"
done
(cd "$out" && sha256sum predecessor.json native.json authenticated.json wrong-address.json > raw.sha256 && sha256sum --strict --quiet -c raw.sha256)
date -u +%FT%T.%NZ > "$out/end.utc"

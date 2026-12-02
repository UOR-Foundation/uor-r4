#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}"); out=$(realpath -m "${2:?new output}"); fit=${3:?detached fit hash}
(cd "$r/grade" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256)
p="$(dirname "$r")/20261124-codex-thirdjobaction"
(cd "$p/results" && sha256sum --strict --quiet -c runtime.sha256)
c="$r/capture/primary"
export UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$p/results/runtime.sha256")
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$p/results/runtime.sha256")
new="$r/writer/target/release/statement-release"
old="$p/writer/target/release/statement-release"
mkdir "$out"; cd "$out"
args=("$c/blind.json" "$c/spans.json" "$c/first-home.json" "$c/pending.json" "$c/rival.json" "$c/successor-rival.json")
sha256sum "$new" "$old" "$d11" "$UOR_FACT_READER" "${args[@]}" "$r/grade/FIT.sha256" > runtime.sha256
date -u +%FT%T.%NZ > start.utc
run() {
  local key=$1 bin=$2 mode=$3
  "$bin" "$d11" "$mode" "${args[@]}" > "$key.json" 2> "$key.stderr"
  jq -en --slurpfile w "$key.json" --slurpfile c "$c/blind.json" '($w[0].rows|map(.id))==($c[0].rows|map(.id)) and ($w[0].rows|length)==64' >/dev/null
}
run predecessor-home "$old" third-action-home
run predecessor-stop "$old" third-action-stop
for arm in native entry eos both decoy; do
  run "$arm" "$new" "fourth-home-$arm"
  run "$arm-stop" "$new" "fourth-home-$arm-stop"
done
sha256sum *.json *.stderr > raw.sha256
date -u +%FT%T.%NZ > end.utc

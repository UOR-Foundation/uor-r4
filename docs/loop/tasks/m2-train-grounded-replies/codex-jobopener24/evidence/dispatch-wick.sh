#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
out=$(realpath -m "${2:?new results directory}")
fit=${3:?detached FIT digest}
(cd "$r/grade" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
prior="$(dirname "$r")/20261124-codex-posthomerelease"
c="$r/capture/primary"
old="$prior/writer/target/release/statement-release"
ctl="$r/writer/target/release/statement-release"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$prior/results/runtime.sha256")
export UOR_FACT_READER="$(dirname "$r")/20261124-codex-factbind/reader/bin/native-fact-reader"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$r/grade/FIT.sha256" "$old" "$ctl" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
args=("$c/blind.json" "$c/spans.json" "$c/first-home.json" "$c/pending.json")
run() {
  local arm=$1
  shift
  "$@" > "$out/$arm.json" 2> "$out/$arm.stderr"
  jq -en --slurpfile a "$out/$arm.json" --slurpfile b "$c/blind.json" \
    '($a[0].rows|map(.id))==($b[0].rows|map(.id))' >/dev/null
}
run predecessor "$old" "$d11" controlled "${args[@]}"
for arm in native authenticated wrong-address; do
  run "$arm" "$ctl" "$d11" "job-$arm" "${args[@]}" "$c/rival.json"
done
(cd "$out" && sha256sum predecessor.json native.json authenticated.json wrong-address.json > raw.sha256 && sha256sum --strict --quiet -c raw.sha256)
date -u +%FT%T.%NZ > "$out/end.utc"

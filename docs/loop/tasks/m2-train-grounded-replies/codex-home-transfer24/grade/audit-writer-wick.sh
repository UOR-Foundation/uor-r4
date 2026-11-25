#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd -P)
root=$(dirname "$g")
old="$(dirname "$root")/20261124-codex-thirdjobaction"
ref="$old/capture/primary"
out=$(realpath -m "${1:?new independent writer audit directory}")
exe=$(realpath "${2:-$root/writer/target/release/statement-release}")
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$old/results/runtime.sha256")
export UOR_FACT_READER
UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$old/results/runtime.sha256")
(cd "$ref" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256)
sha256sum --quiet --strict -c "$old/results/runtime.sha256"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
jq -ec '[.rows[] | select(.conditions.family=="after-first-answer" and
   ((.sources.home.value | startswith("black")) or (.sources.home.value | startswith("blue"))))]' "$ref/reference.json" > "$out/reference.json"
jq -e 'length==4' "$out/reference.json" >/dev/null
packet=()
for name in blind spans first-home pending rival successor-rival; do
    jq -e --slurpfile wanted "$out/reference.json" '($wanted[0]|map(.id)) as $ids |
        .rows |= map(select(.id as $id|$ids|index($id))) | select(.rows|length==4)' "$ref/$name.json" > "$out/$name.json"
    packet+=("$out/$name.json")
done
sha256sum "$exe" "$d11" "$UOR_FACT_READER" "$g/audit-writer-wick.sh" "$g/audit-writer.jq" "${packet[@]}" "$out/reference.json" > "$out/inputs.sha256"
for arm in native entry eos both decoy; do
    for suffix in '' '-stop'; do
        "$exe" "$d11" "fourth-home-$arm$suffix" "${packet[@]}" > "$out/$arm$suffix.json" 2> "$out/$arm$suffix.stderr"
    done
done
for action in home stop; do
    jq -ec --slurpfile wanted "$out/reference.json" '($wanted[0]|map(.id)) as $ids |
        .rows |= map(select(.id as $id|$ids|index($id))) | select(.rows|length==4)' "$old/results/$action.json" > "$out/prior-$action.json"
done
for cap in 38 39 40 41; do
    "$exe" "$d11" finite-fourth-home-both "${packet[@]}" "$cap" > "$out/cap-$cap.json" 2> "$out/cap-$cap.stderr"
done
jq -n -e --slurpfile refs "$out/reference.json" --slurpfile prior_stop "$out/prior-stop.json" \
  --slurpfile prior_home "$out/prior-home.json" --slurpfile native "$out/native.json" \
  --slurpfile entry "$out/entry.json" --slurpfile eos "$out/eos.json" --slurpfile both "$out/both.json" \
  --slurpfile decoy "$out/decoy.json" --slurpfile native_stop "$out/native-stop.json" \
  --slurpfile entry_stop "$out/entry-stop.json" --slurpfile eos_stop "$out/eos-stop.json" \
  --slurpfile both_stop "$out/both-stop.json" --slurpfile decoy_stop "$out/decoy-stop.json" \
  --slurpfile cap40 "$out/cap-40.json" --slurpfile cap41 "$out/cap-41.json" \
  --slurpfile cap38 "$out/cap-38.json" --slurpfile cap39 "$out/cap-39.json" \
  -f "$g/audit-writer.jq" > "$out/check.json"
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && find . -maxdepth 1 -type f ! -name CHECK.sha256 -print0 | sort -z | xargs -0 sha256sum > CHECK.sha256)

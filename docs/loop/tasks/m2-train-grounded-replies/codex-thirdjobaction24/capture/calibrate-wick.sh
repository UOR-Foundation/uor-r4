#!/usr/bin/env bash
set -euo pipefail
runs=/mnt/plexpool/uor-r4-corpus/runs
released="$runs/20261124-codex-jobvalueentry"
archive="$runs/20261124-codex-jobvalueentry-archive"
base=$(realpath "${1:?unit capture work directory}")
out="$base/calibration"
mkdir "$out"
(cd "$archive" && sha256sum --strict -c SHA256SUMS)
c="$archive/restored/capture/primary"
(cd "$c" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256 raw.sha256)
(cd "$archive/restored/results" && sha256sum --quiet --strict -c raw.sha256)
sha256sum --quiet --strict -c "$released/results/runtime.sha256"
exe=$(awk '$2 ~ /jobvalueentry\/writer\/target\/release\/statement-release$/ {print $2}' "$released/results/runtime.sha256")
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$released/results/runtime.sha256")
export UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$released/results/runtime.sha256")
packet=("$c"/{blind,spans,first-home,pending,rival,successor-rival}.json)
sha256sum "$exe" "$d11" "$UOR_FACT_READER" "${packet[@]}" "$c/reference.json"     "$archive/restored/results/job.json" "$base/calibration.jq" > "$out/inputs.sha256"
date -u +%FT%T.%NZ > "$out/start.utc"
"$exe" "$d11" value-job "${packet[@]}" > "$out/job.json" 2> "$out/job.stderr"
cmp "$out/job.json" "$archive/restored/results/job.json"
cmp "$out/job.stderr" "$archive/restored/results/job.stderr"
jq -ce --slurpfile archived "$c/reference.json" -f "$base/calibration.jq" "$out/job.json" > "$out/summary.json"
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && sha256sum inputs.sha256 start.utc end.utc job.json job.stderr summary.json > calibration.sha256)

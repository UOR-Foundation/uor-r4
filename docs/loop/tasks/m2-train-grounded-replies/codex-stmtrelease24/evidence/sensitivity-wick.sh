#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new supplemental root}")
reader=$(realpath "${3:?independently sealed sensitivity executable}")
test "$reader" = "$(realpath "$r/statement/sensitivity/bin/native-statement-reader")"
seal=$(realpath "${4:?sensitivity FIT manifest}")
sha=${5:?detached FIT digest}
p="$(dirname "$r")/20261124-codex-factbind"
g="$r/grade"
c="$r/capture/statement"
d11=$(awk 'NR==2{print $2}' "$r/capture/frozen-inputs.sha256")
(cd "$(dirname "$seal")" && echo "$sha  $(basename "$seal")" | sha256sum --quiet --strict -c - && sha256sum --quiet --strict -c "$(basename "$seal")" pins.sha256)
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
export UOR_FACT_READER="$reader"
"$p/writer/target/release/factbind-batch" "$d11" ii "$c/blind.json" > "$out/drop-exact.json" 2> "$out/stderr"
jq -ce --slurpfile raw "$out/drop-exact.json" --slurpfile blind "$c/blind.json" --slurpfile copy "$c/copy.json" \
   -f "$g/grade.jq" "$c/reference.json" > "$out/drop-exact.rows.json"
jq -ce -f "$g/summary.jq" "$out/drop-exact.rows.json" > "$out/drop-exact.summary.json"
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && sha256sum *.json > result.sha256 && sha256sum --quiet --strict -c result.sha256)

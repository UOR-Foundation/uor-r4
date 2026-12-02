#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new capture audit directory}")
c="$r/capture"
p="$c/primary"
g="$r/grade"
mkdir "$out"
(cd "$c" && sha256sum --strict -c DESIGN.sha256) > "$out/design.check"
(cd "$p" && sha256sum --strict -c CAPTURE.sha256 raw.sha256 packets.sha256) > "$out/primary.check"
(cd "$c/replay-stock" && sha256sum --strict -c CAPTURE.sha256 raw.sha256 packets.sha256) > "$out/stock-replay.check"
cmp "$p/raw.sha256" "$c/replay-stock/raw.sha256"
cmp "$p/packets.sha256" "$c/replay-stock/packets.sha256"
sha256sum "$p"/{CAPTURE.sha256,packets.sha256,raw.sha256,reference.json,blind.json,spans.json,first-home.json,pending.json,rival.json,successor-rival.json} > "$out/inputs.sha256"
jq -e -L "$g" -L "$g/inherited" --argjson vocab '[]' --argjson budget 48 \
  --slurpfile blind "$p/blind.json" --slurpfile spans "$p/spans.json" --slurpfile first "$p/first-home.json" \
  --slurpfile pending "$p/pending.json" --slurpfile rival "$p/rival.json" --slurpfile opener "$p/opener-reference.json" \
  --slurpfile next "$p/successor-rival.json" -f "$g/capture-audit.jq" "$p/reference.json" > "$out/reconstructed.json"
(cd "$out" && sha256sum ./*.check inputs.sha256 reconstructed.json > CAPTURE-AUDIT.sha256)

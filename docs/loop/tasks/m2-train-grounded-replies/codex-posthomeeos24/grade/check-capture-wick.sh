#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
r=$(dirname "$g")
c="$r/capture/v2"
p="$c/primary"
past="$(dirname "$r")/20261124-codex-stmtrelease"
out=$(realpath -m "${1:?fresh capture verification directory}")
mkdir "$out"
(cd "$c" && sha256sum --strict -c DESIGN.sha256 frozen-inputs.sha256 script-files.sha256) > "$out/design.check"
(cd "$p" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > "$out/capture.check"
cmp "$p/reference.json" "$c/replay-stock/reference.json"
(cd "$c/replay-stock" && sha256sum --strict -c "$p/packets.sha256" "$p/raw.sha256") > "$out/stock-replay.check"
cmp "$c/frozen-inputs.sha256" "$past/capture/frozen-inputs.sha256"
(cd "$past/results/release" && sha256sum --strict -c raw.sha256) > "$out/old-evidence.check"
(cd "$past/release" && sha256sum --strict -c CANDIDATE.sha256) > "$out/old-writer.check"
jq -e -L "$g" --slurpfile vocab "$g/finite/vocab.json" \
  --slurpfile blind "$p/blind.json" --slurpfile spans "$p/spans.json" --slurpfile first "$p/first-home.json" \
  --slurpfile pending "$p/pending.json" --slurpfile swapped "$p/pending-swapped.json" --slurpfile copy "$p/copy.json" \
  -f "$g/references.jq" "$p/reference.json" > "$out/references.json"
(cd "$out" && sha256sum *.check references.json > CAPTURE-AUDIT.sha256)

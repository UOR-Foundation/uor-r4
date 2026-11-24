#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?original capture recipe}")
packet=$(realpath "${2:?original packet directory}")
out=$(realpath -m "${3:?new output directory}")
mkdir "$out"
cp -r "$packet"/{scripts,manifest.json,expected-unlocated.json} "$out/"
bash "$base/collect.sh" capture "$out"
bash "$base/collect.sh" verify "$out"
(cd "$out" && sha256sum --quiet --strict -c "$packet/raw.sha256" "$packet/packets.sha256")
echo 'Stock transcripts, stderr, exits, original address maps, reference, and physical pair checks match byte for byte.' > "$out/stock-replay.check"

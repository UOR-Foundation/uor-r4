#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?original primary capture recipe}")
packet=$(realpath "${2:?original packet directory}")
out=$(realpath -m "${3:?new output directory}")
mkdir "$out"
cp -r "$packet"/{scripts,manifest.json} "$out/"
bash "$base/collect.sh" capture "$out"
bash "$base/collect.sh" verify "$out"
(cd "$out" && sha256sum --quiet --strict -c "$packet/raw.sha256" "$packet/packets.sha256")
echo 'All 128 stock transcripts, stderr streams and exits match. The reached blind/role/span packets, complete references, paired check, census and bridge trigger reproduce their original digests.' > "$out/stock-replay.check"

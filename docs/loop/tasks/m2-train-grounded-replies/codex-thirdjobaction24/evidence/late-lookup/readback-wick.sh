#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?sealed third-job run}")
binary=$(realpath "${2:?compiled late-ladder observer}")
out=$(realpath "${3:?new readback output directory}")
recipe=$(realpath "$(dirname "$0")")
d11="$(dirname "$run")/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
capture="$run/capture/primary"
raw="$run/results"
recount="$run/recount"
(
    cd "$capture"
    echo 'aeff1a19b4c00da48a4258a9424d3e4f15b0151401afc92b1c30a8b510bab703  CAPTURE.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet CAPTURE.sha256 packets.sha256 raw.sha256
)
(
    cd "$raw"
    echo 'd8baa4615e33ca3b410e63c0bed13dc18f41a27b22366aa69816c7c7204a942f  raw.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet raw.sha256
)
(
    cd "$recount"
    echo '66e8d1e2e2f60f45f9fd7f8b97dbf321715da55a332ac12dedab9fb615220e7f  recount.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet recount.sha256
)
cd "$out"
test ! -e CHECKS.sha256
sha256sum "$d11" "$binary" "$capture/reference.json" "$raw/home.json" "$recount/home.json" \
    "$recipe/"{observer.patch,observe.rs,build-wick.sh,readback-wick.sh,prepare.jq,enrich.jq,summarize.jq} > INPUTS.sha256
jq --slurpfile reference "$capture/reference.json" --slurpfile stream "$raw/home.json" \
    -f "$recipe/prepare.jq" "$recount/home.json" > raw-prefixes.json
jq 'map({key,prefix})' raw-prefixes.json > queries.json
"$binary" "$d11" queries.json > reader.json
jq --slurpfile observed reader.json -f "$recipe/enrich.jq" raw-prefixes.json > sites.json
jq -f "$recipe/summarize.jq" sites.json > summary.json
sha256sum INPUTS.sha256 raw-prefixes.json queries.json reader.json sites.json summary.json > CHECKS.sha256
sha256sum -c --quiet CHECKS.sha256

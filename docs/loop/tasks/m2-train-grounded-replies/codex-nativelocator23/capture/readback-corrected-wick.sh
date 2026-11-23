#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
test ! -e CAPTURE.sha256
sha256sum -c BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 > correction-inputs.check

if jq -ef packet-readback.jq --slurpfile sources source-spans.json \
    --slurpfile gold reference-final.json --slurpfile refs reference-with-history.json \
    --slurpfile ordinary ordinary-replies.json --slurpfile strict writer-input.json \
    --slurpfile conditions conditions.json home-writer-input.json \
    > packet-initial.stdout 2> packet-initial.stderr; then
    exit 1
fi
grep -q 'packet, source, history or stop mismatch' packet-initial.stderr

sed -e 's/jq -ef packet-readback\.jq --slurpfile/jq -ef packet-readback-corrected.jq --slurpfile/' \
    -e '/bind-addresses.stdout bind-addresses.stderr blind-seal.utc/s/> CAPTURE.sha256$/READBACK.md packet-readback-corrected.jq readback-corrected-wick.sh corrected-entrypoint.sh correction-inputs.check packet-initial.stdout packet-initial.stderr > CAPTURE.sha256/' \
    collect.sh > corrected-entrypoint.sh
bash corrected-entrypoint.sh readback

#!/usr/bin/env bash
set -euo pipefail
umask 077
verifier=$(realpath "${1:?pinned route verifier}")
binary_pin=${2:?verifier SHA-256}
model=$(realpath "${3:?endpoint model}")
model_pin=${4:?endpoint model SHA-256}
capture=$(realpath "${5:?sealed endpoint capture}")
out=${6:?fresh readback directory}
receipt=${7:?fresh coordinator receipt}
printf '%s  %s\n' "$binary_pin" "$verifier" | sha256sum --strict --status -c -
(cd "$capture" && sha256sum --strict --status -c members.sha256)
mkdir -- "$out"
out=$(realpath "$out")
for panel in natural regression; do
    "$verifier" "$model" "$model_pin" "$capture/$panel" > "$out/$panel.json"
done
hash() { sha256sum "$1" | cut -d ' ' -f1; }
jq -n -e --arg endpoint "$(basename "$capture")" --arg model "$model_pin" \
    --arg binary "$binary_pin" --arg nh "$(hash "$out/natural.json")" \
    --arg rh "$(hash "$out/regression.json")" --arg out "$out" \
    --slurpfile natural "$out/natural.json" --slurpfile regression "$out/regression.json" '
    {
        schema:"uor-r4-v3-release-route-parity-endpoint/1",
        endpoint:$endpoint,model_sha256:$model,binary_sha256:$binary,
        natural:{verified:$natural[0].verified,readback:($out+"/natural.json"),
            readback_sha256:$nh,cuda_sha256:$natural[0].cuda_capture_sha256},
        regression:{verified:$regression[0].verified,readback:($out+"/regression.json"),
            readback_sha256:$rh,cuda_sha256:$regression[0].cuda_capture_sha256}
    } | select(.natural.verified==12 and .regression.verified==16)
' > "$out/endpoint.json"
(set -o noclobber; cat "$out/endpoint.json" > "$receipt")
sha256sum "$receipt"

#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# != 3 && $# != 5 ]]; then
    printf '%s\n' 'usage: grade.sh PACKET_ROOT GPU_ROWS GPU_ROWS_SHA256 [STOCK_ROWS STOCK_ROWS_SHA256]' >&2
    exit 2
fi
packet=$1
gpu=$2
stock=/dev/null
grader=$(cd "$(dirname "$0")" && pwd)
if command -v sha256sum >/dev/null; then
    checksum=(sha256sum -c)
else
    checksum=(shasum -a 256 -c)
fi
verify() {
    [[ $1 =~ ^[a-f0-9]{64}$ ]]
    printf '%s  %s\n' "$1" "$2" | "${checksum[@]}" >&2
}
verify 612073175248d50568dbb43e060d9bfcc6ed1efee6ae19745d24a3ded509f510 "$packet/output/pairs.jsonl"
verify 5d217b5376e5e45e28b8939ddfdc45f8ed76b37554b009bce15ebc8dd42dc592 "$packet/output/provenance.jsonl"
verify 04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072 "$packet/inputs/train.jsonl"
verify "$3" "$gpu"
if [[ $# == 5 ]]; then
    stock=$4
    verify "$5" "$stock"
fi
exec jq -n --slurpfile pairs "$packet/output/pairs.jsonl" \
    --slurpfile provenance "$packet/output/provenance.jsonl" \
    --slurpfile gold "$packet/inputs/train.jsonl" --slurpfile stock "$stock" \
    -f "$grader/grade.jq" "$gpu"

#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
run=$(mktemp -d "$stage/fixture-finite-pin.XXXXXXXX")
trap 'rm -rf -- "$run"' EXIT
source "$stage/finite-origin.sh"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
check(){ [[ -f "$1" && "$2" =~ ^[0-9a-f]{64}$ && $(sha "$1") == "$2" ]]; }
jq -n --slurpfile pins "$stage/finite-pin.json" '{sequential_finite:$pins[0]}' >"$run/verification-input.json"
finite_origin "$run/verification-input.json" /mnt/plexpool/uor-r4-corpus/runs "$stage/finite-pin.json"
jq '.sequential_finite.result_sha256="wrong"' "$run/verification-input.json" >"$run/wrong-pin.json"
if (set -e; finite_origin "$run/wrong-pin.json" /mnt/plexpool/uor-r4-corpus/runs "$stage/finite-pin.json"); then exit 8; fi
printf '%s\n' 'PASS physical finite origin and seal independently read back; wrong result pin refused'

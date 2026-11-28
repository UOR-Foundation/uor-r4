#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
stub="$scratch/nvidia-smi"

reject() {
    local name=$1 message=$2
    if PATH="$scratch" /bin/bash "$here/require-idle.sh" 2>"$scratch/stderr"; then
        echo "$name unexpectedly accepted" >&2
        exit 1
    fi
    grep -Fxq "$message" "$scratch/stderr"
    printf '%s: rejected\n' "$name"
}

reject unavailable "Wick GPU process query failed"
printf '#!/bin/sh\nexit 1\n' > "$stub"
chmod u+x "$stub"
reject fails-empty "Wick GPU process query failed"
printf '#!/bin/sh\nexit 0\n' > "$stub"
PATH="$scratch" /bin/bash "$here/require-idle.sh"
echo "healthy-empty: accepted"
printf '#!/bin/sh\nprintf "1234\\n4567\\n"\n' > "$stub"
reject occupied "Wick GPU already has active compute processes"

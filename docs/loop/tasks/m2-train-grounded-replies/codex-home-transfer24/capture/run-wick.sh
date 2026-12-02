#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
old="$(dirname "$(dirname "$base")")/20261124-codex-thirdjobaction/capture"
cd "$base"
case "${1:?prepare|collect}" in
prepare)
    # The old source is read-only. These are the same typed capture operators.
    while read -r _ file; do
        cp --no-clobber "$old/$file" "$file"
    done < inherited.sha256
    sha256sum --strict -c inherited.sha256
    bash calibrate-wick.sh .
    bash collect.sh prepare
    bash collect.sh seal
    sha256sum run-wick.sh inherited.sha256 DESIGN.sha256 > TRANSFER-DESIGN.sha256
    sha256sum --strict -c TRANSFER-DESIGN.sha256
    ;;
collect)
    sha256sum --strict -c TRANSFER-DESIGN.sha256
    bash collect.sh capture primary
    bash collect.sh verify primary
    bash replay.sh . primary replay-stock
    bash check-wick.sh .
    ;;
*) exit 2;;
esac

#!/usr/bin/env bash
set -euo pipefail
source=$(realpath "${1:?predecessor recipe}")
cd "$(dirname "$0")"
base=$(pwd -P)
(cd "$source" && sha256sum --strict -c "$base/predecessor.sha256")
while read -r _ file; do
    test ! -e "$file"
    cp "$source/$file" "$file"
done < predecessor.sha256
patch --batch --fuzz=0 -p1 < capture.patch

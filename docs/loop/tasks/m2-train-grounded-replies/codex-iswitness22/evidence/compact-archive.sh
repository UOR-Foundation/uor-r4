#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
archive=$(realpath "$2")
mkdir "$archive/hub"
stage=$(mktemp -d "$run/compact-stage.XXXXXX")
verify=$(mktemp -d "$run/compact-verify.XXXXXX")
(cd "$archive" && sha256sum -c SHA256SUMS)
tar --zstd -xf "$archive/evidence.tar.zst" -C "$stage"
# Coalesce only in the expendable extracted copy. Keep distinct file modes.
hardlink --ignore-time --minimum-size 131072 "$stage"
tar -I 'zstd -7' -cf "$archive/hub/evidence.tar.zst" -C "$stage" --files-from="$archive/members"
tar --zstd -xf "$archive/hub/evidence.tar.zst" -C "$verify"
while IFS= read -r member; do cmp "$run/$member" "$verify/$member"; done < "$archive/members"
(cd "$verify/results" && sha256sum -c raw.sha256)
(cd "$archive/hub" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -c "$archive/evidence.tar.zst" "$archive/hub/evidence.tar.zst"

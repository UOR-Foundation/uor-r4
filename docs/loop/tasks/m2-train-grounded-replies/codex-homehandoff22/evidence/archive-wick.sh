#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
archive=$(realpath -m "$2")
mkdir "$archive"
cd "$run"
(cd writer && tar -cf - source | zstd -q -o full-source.tar.zst)
find capture* analysis audit checks writer results grade independent -type f \
  ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' ! -path 'writer/target/*' \
  ! -path 'writer/test-target/*' ! -path 'writer/source/*' > "$archive/members"
find writer/source/docs/labs/question-causal-state/home-handoff writer/source/crates/uor-r4-discrete -type f >> "$archive/members"
printf '%s\n' writer/target/release/home-handoff >> "$archive/members"
LC_ALL=C sort -u -o "$archive/members" "$archive/members"
tar --zstd -cf "$archive/evidence.tar.zst" --files-from="$archive/members"
check=$(mktemp -d "$run/archive-readback.XXXXXX")
tar --zstd -xf "$archive/evidence.tar.zst" -C "$check"
while IFS= read -r path; do cmp -- "$path" "$check/$path"; done < "$archive/members"
(cd "$check/writer" && tar --zstd -xf full-source.tar.zst && sha256sum -c source-tree.sha256 > /dev/null && sha256sum -c source-and-binary.sha256 > /dev/null)
(cd "$check/results" && sha256sum -c raw.sha256)
(cd "$check/capture" && sha256sum -c HOME-HANDOFF.sha256 > /dev/null)
(cd "$check/audit" && sha256sum -c FIT.sha256 > /dev/null)
(cd "$archive" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -l "$archive/members"

#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
archive=$(realpath -m "$2")
mkdir "$archive"
cd "$run"
# Preserve the writer source with symlinks as a single member so replay
# is independent of future HEAD or the lifetime of the preparation tree.
cp --reflink=auto writer/full-source.tar.zst "$archive/writer-source.tar.zst"
find capture* analysis audit checks writer results grade independent -type f \
  ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' ! -path 'writer/target/*' \
  ! -path 'writer/full-source.tar.zst' ! -path 'writer/test-target/*' ! -path 'writer/source/*' > "$archive/members"
printf '%s\n' writer/target/release/form-order >> "$archive/members"
LC_ALL=C sort -u -o "$archive/members" "$archive/members"
tar --zstd -cf "$archive/evidence.tar.zst" --files-from="$archive/members"
check=$(mktemp -d "$run/archive-readback.XXXXXX")
tar --zstd -xf "$archive/evidence.tar.zst" -C "$check"
while IFS= read -r path; do cmp -- "$path" "$check/$path"; done < "$archive/members"
(cd "$check/writer" && ln "$archive/writer-source.tar.zst" full-source.tar.zst && tar --zstd -xf full-source.tar.zst && sha256sum -c source-tree.sha256 > /dev/null && sha256sum -c source-and-binary.sha256 > /dev/null)
(cd "$check/results" && sha256sum -c raw.sha256)
(cd "$check/audit" && sha256sum -c FIT.sha256 > /dev/null)
(cd "$archive" && sha256sum evidence.tar.zst writer-source.tar.zst > SHA256SUMS)
wc -l "$archive/members"

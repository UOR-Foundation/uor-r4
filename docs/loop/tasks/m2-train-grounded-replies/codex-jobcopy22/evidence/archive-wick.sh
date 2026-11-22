#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
archive=$(realpath -m "$2")
parent=$(realpath "$3")
base=$(realpath "$4")
mkdir "$archive"
cd "$run"
# Parent source is already published by exact hash at the #4158 Hub revision.
# The new project snapshot differs only in individual source files.
printf '%s  %s\n' a06aebaa803852c446a0a223c6b9ddc3e0ce19041e9cf45af064e140859c856c "$base" | sha256sum -c -
# The source snapshots use different separators for the same link/target pairs.
sed 's/ -> /|/' "$parent/source-tree-symlinks.txt" | cmp - writer/source-tree-symlinks.txt
awk 'FNR==NR {old[substr($0,67)]=$1; next} {path=substr($0,67); if (!(path in old) || old[path]!=$1) print "writer/" path; delete old[path]} END {for (p in old) {print "Parent path removed: " p > "/dev/stderr"; exit 1}}' \
  "$parent/source-tree.sha256" writer/source-tree.sha256 > "$archive/changed-source"
roots=(capture* analysis audit writer results grade independent)
if [[ -d checks ]]; then roots+=(checks); fi
find "${roots[@]}" -type f \
  ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' ! -path 'writer/target/*' \
  ! -path 'writer/full-source.tar.zst' ! -path 'writer/test-target/*' ! -path 'writer/source/*' > "$archive/members"
cat "$archive/changed-source" >> "$archive/members"
awk '$2 ~ /^target\/release\// {print "writer/" $2}' writer/source-and-binary.sha256 >> "$archive/members"
LC_ALL=C sort -u -o "$archive/members" "$archive/members"
tar --zstd -cf "$archive/evidence.tar.zst" --files-from="$archive/members"
check=$(mktemp -d "$run/archive-readback.XXXXXX")
mkdir "$check/writer"
tar --zstd -xf "$base" -C "$check/writer"
tar --zstd -xf "$archive/evidence.tar.zst" -C "$check"
while IFS= read -r path; do cmp -- "$path" "$check/$path"; done < "$archive/members"
(cd "$check/writer" && sha256sum -c source-tree.sha256 > /dev/null && sha256sum -c source-and-binary.sha256 > /dev/null &&
   find source -type f | LC_ALL=C sort > "$check/rebuilt-paths" &&
   cut -c67- source-tree.sha256 | LC_ALL=C sort | cmp - "$check/rebuilt-paths" &&
   find source -type l -printf '%p|%l\n' | LC_ALL=C sort | cmp - source-tree-symlinks.txt)
(cd "$check/results" && sha256sum -c raw.sha256)
(cd "$check/audit" && sha256sum -c FIT.sha256 > /dev/null)
(cd "$archive" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -l "$archive/changed-source" "$archive/members"

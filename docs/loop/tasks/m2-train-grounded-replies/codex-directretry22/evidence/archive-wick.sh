#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
dest=$(realpath -m "$2")
base=$(realpath "$3")
base_archive=$(realpath "$4")
mkdir "$dest"
cd "$root"
printf '%s  %s\n' a06aebaa803852c446a0a223c6b9ddc3e0ce19041e9cf45af064e140859c856c "$base_archive" | sha256sum -c -
find capture analysis audit audit-v2 writer writer-v2 results grade -type f \
  ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' ! -path 'writer*/target/*' \
  ! -path 'writer*/test-target/*' ! -path 'writer*/source/*' > "$dest/members"
for dir in writer writer-v2; do
  awk -v dir="$dir" 'FNR==NR {before[substr($0,67)]=$1; next}
    {path=substr($0,67); if (before[path]!=$1) print dir "/" path; delete before[path]}
    END {for (p in before) {print "base path removed: " p > "/dev/stderr"; exit 1}}' \
    "$base/source-tree.sha256" "$dir/source-tree.sha256" > "$dest/$dir.changed"
  cat "$dest/$dir.changed" >> "$dest/members"
  awk -v dir="$dir" '$2 ~ /^target\/release\// {print dir "/" $2}' "$dir/source-and-binary.sha256" >> "$dest/members"
done
LC_ALL=C sort -u -o "$dest/members" "$dest/members"
stage=$(mktemp -d "$root/archive-stage.XXXXXX")
restore=$(mktemp -d "$root/archive-restore.XXXXXX")
tar -cf - --files-from="$dest/members" | tar -xf - -C "$stage"
hardlink --ignore-time --minimum-size 131072 "$stage"
tar -I 'zstd -7' -cf "$dest/evidence.tar.zst" -C "$stage" --files-from="$dest/members"
for dir in writer writer-v2; do
  mkdir "$restore/$dir"
  tar --zstd -xf "$base_archive" -C "$restore/$dir"
done
tar --zstd -xf "$dest/evidence.tar.zst" -C "$restore"
while IFS= read -r f; do cmp "$f" "$restore/$f"; done < "$dest/members"
for dir in writer writer-v2; do
  (
    cd "$restore/$dir"
    sha256sum -c source-tree.sha256 source-and-binary.sha256 > /dev/null
    find source -type f | LC_ALL=C sort > "$restore/restored-files"
    cut -c67- source-tree.sha256 | LC_ALL=C sort | cmp - "$restore/restored-files"
    find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > "$restore/restored-links"
    sed 's/|/ -> /' source-tree-symlinks.txt | LC_ALL=C sort | cmp - "$restore/restored-links"
  )
done
(cd "$restore/results" && sha256sum -c raw.sha256)
for dir in audit audit-v2; do (cd "$restore/$dir" && sha256sum -c FIT.sha256 > /dev/null); done
(cd "$dest" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -l "$dest/"{writer.changed,writer-v2.changed,members}
wc -c "$dest/evidence.tar.zst"

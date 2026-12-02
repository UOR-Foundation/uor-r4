#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
dest=$(realpath -m "$2")
base_source=$(realpath "$3")
base_archive=$(realpath "$4")
mkdir "$dest"
cd "$root"
printf '%s  %s\n' a06aebaa803852c446a0a223c6b9ddc3e0ce19041e9cf45af064e140859c856c "$base_archive" | sha256sum -c -
awk 'FNR==NR {before[substr($0,67)]=$1; next} {path=substr($0,67); if (before[path]!=$1) print "writer/" path; delete before[path]} END {for (p in before) {print "base path removed: " p > "/dev/stderr"; exit 1}}' \
  "$base_source/source-tree.sha256" writer/source-tree.sha256 > "$dest/changed-source"
# The pinned base supplies the full writer tree. Keep all outputs, source delta,
# portable recipes and executable; omit intermediate build products.
roots=(capture analysis audit writer results grade)
for rootdir in capture-*; do if [[ -d $rootdir ]]; then roots+=("$rootdir"); fi; done
if [[ -d independent ]]; then roots+=(independent); fi
find "${roots[@]}" -type f \
  ! -path 'capture/novelty-git/*' ! -path '*/.git/*' ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' ! -path 'writer/target/*' ! -path 'writer/expanded-target/*' \
  ! -path 'capture/postverify/target/release/deps/*' ! -path 'capture/postverify/target/release/build/*' ! -path 'capture/postverify/target/release/incremental/*' \
  ! -path 'writer/full-source.tar.zst' ! -path 'writer/test-target/*' ! -path 'writer/source/*' > "$dest/members"
cat "$dest/changed-source" >> "$dest/members"
awk '$2 ~ /^(expanded-)?target\/release\// {print "writer/" $2}' writer/CANDIDATE.sha256 >> "$dest/members"
LC_ALL=C sort -u -o "$dest/members" "$dest/members"
stage=$(mktemp -d "$root/archive-stage.XXXXXX")
restore=$(mktemp -d "$root/archive-restore.XXXXXX")
tar -cf - --files-from="$dest/members" | tar -xf - -C "$stage"
hardlink --ignore-time --minimum-size 131072 "$stage"
tar -I 'zstd -7' -cf "$dest/evidence.tar.zst" -C "$stage" --files-from="$dest/members"
mkdir "$restore/writer"
tar --zstd -xf "$base_archive" -C "$restore/writer"
tar --zstd -xf "$dest/evidence.tar.zst" -C "$restore"
while IFS= read -r f; do cmp "$f" "$restore/$f"; done < "$dest/members"
(
  cd "$restore/writer"
  sha256sum -c source-tree.sha256 > /dev/null
  sha256sum -c CANDIDATE.sha256 > /dev/null
  find source -type f | LC_ALL=C sort > "$restore/restored-files"
  cut -c67- source-tree.sha256 | LC_ALL=C sort | cmp - "$restore/restored-files"
  find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > "$restore/restored-links"
  sed 's/|/ -> /' source-tree-symlinks.txt | LC_ALL=C sort | cmp - "$restore/restored-links"
)
(cd "$restore/capture" && sha256sum --quiet -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256)
(cd "$restore/grade" && sha256sum --quiet -c grade.sha256)
(cd "$restore/results" && sha256sum -c raw.sha256)
(cd "$restore/audit" && sha256sum -c FIT.sha256 > /dev/null)
(cd "$dest" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -l "$dest/changed-source" "$dest/members"
wc -c "$dest/evidence.tar.zst"

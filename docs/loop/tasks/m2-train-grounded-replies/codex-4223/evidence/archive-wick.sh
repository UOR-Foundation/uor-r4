#!/usr/bin/env bash
# Restore a small source overlay onto the pinned form-order writer tree.
set -euo pipefail
r=$(realpath "$1")
d=$(realpath -m "$2")
b=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-form-order/writer
archive=/mnt/plexpool/uor-r4-corpus/archives/codex-form-order-20261122/writer-source.tar.zst
mkdir "$d"
printf '%s  %s\n' a06aebaa803852c446a0a223c6b9ddc3e0ce19041e9cf45af064e140859c856c "$archive" | sha256sum --strict -c -
cd "$r"
(cd writer && find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$d/source.sha256"
awk 'FNR==NR {base[substr($0,67)]=$1; next}
 {p=substr($0,67); if (base[p]!=$1) print "writer/" p; delete base[p]}
 END {for (p in base){print "missing inherited file " p > "/dev/stderr"; exit 1}}' \
 "$b/source-tree.sha256" "$d/source.sha256" > "$d/changed-source"
roots=(analysis capture grade recount readback-calibration writer results)
for dir in writer-preflight; do if [[ -d $dir ]]; then roots+=("$dir"); fi; done
for dir in capture-*; do if [[ -d $dir ]]; then roots+=("$dir"); fi; done
find "${roots[@]}" -type f ! -path '*/.git/*' ! -path '*/novelty-git/*' \
  ! -path 'grade/scored.*/*' ! -path 'grade/results/scored.*/*' ! -path 'grade/preflight.*/*' ! -path 'grade/finite-diagnosis.*/*' ! -path 'grade/packet-preflight.*/*' ! -path 'grade/packet-diagnosis.*/*' ! -path 'grade/history-check.*/*' ! -path 'grade/historical/*' ! -path 'grade/historical.*/*' ! -path 'grade/grade-finite.*/*' \
  ! -path 'writer/source/*' ! -path 'writer/attempt-*/source/*' ! -path '*/target/*' ! -path '*-target/*' \
  ! -path '*/archive-restore.*/*' ! -path '*/archive-stage.*/*' > "$d/members"
cat "$d/changed-source" >> "$d/members"
# Retain the actual binary that was dispatched, and the ordinary capture producer where present.
candidate=$(sed -n '2p' grade/dispatch-inputs.sha256 | cut -c67-)
realpath --relative-to="$r" "$candidate" >> "$d/members"
find capture -type f -path '*/release/third-period-ordinary-capture' >> "$d/members"
LC_ALL=C sort -u -o "$d/members" "$d/members"
stage=$(mktemp -d "$r/archive-stage.XXXXXX")
restore=$(mktemp -d "$r/archive-restore.XXXXXX")
tar -cf - -T "$d/members" | tar -xf - -C "$stage"
hardlink --ignore-time --minimum-size 131072 "$stage"
tar -I 'zstd -7' -cf "$d/evidence.tar.zst" -C "$stage" -T "$d/members"
mkdir "$restore/writer"
tar --zstd -xf "$archive" -C "$restore/writer"
tar --zstd -xf "$d/evidence.tar.zst" -C "$restore"
(cd "$restore/writer" && sha256sum --quiet -c "$d/source.sha256")
(cd writer && find source -type l -printf '%p -> %l\n' | LC_ALL=C sort) > "$d/source-links"
(cd "$restore/writer" && find source -type l -printf '%p -> %l\n' | LC_ALL=C sort) | cmp "$d/source-links" -
(cd "$restore/results" && sha256sum --quiet -c raw.sha256)
(cd "$restore/recount" && sha256sum --quiet -c recount.sha256)
while IFS= read -r f; do cmp "$f" "$restore/$f"; done < "$d/members"
(cd "$d" && sha256sum evidence.tar.zst > SHA256SUMS && wc -l members changed-source && wc -c evidence.tar.zst)

#!/usr/bin/env bash
# Keep the compact, runnable Wick continuation. Its writer patch applies to the
# separately archived, byte-pinned homepara source tree.
set -euo pipefail
r=$(realpath "$1")
archive=$(realpath -m "$2")
mkdir "$archive"
cd "$r"
mkdir "$archive/verify"
find capture -maxdepth 1 -type f > "$archive/members"
find capture/transcripts capture/stderr -type f >> "$archive/members"
find capture/scripts capture/tool -type f >> "$archive/members"
find capture/owned-capture-target/release -maxdepth 1 -type f -perm -100 >> "$archive/members"
find writer/recipe -type f >> "$archive/members"
find results recount verification writer/finite -type f >> "$archive/members"
find analysis -maxdepth 1 -type f ! -name '*calibration-input.json' >> "$archive/members"
find grade -maxdepth 1 -type f >> "$archive/members"
find grade/results -maxdepth 1 -type f >> "$archive/members"
find writer -maxdepth 1 -type f >> "$archive/members"
cut -c67- grade/dispatch-inputs.sha256 | sed -n '2p' | xargs realpath --relative-to="$r" >> "$archive/members"
# Include the exact dispatched recipe, delta and review inputs supplied by this unit.
find recipes -type f >> "$archive/members"
LC_ALL=C sort -u -o "$archive/members" "$archive/members"
tar -I 'zstd -8' -cf "$archive/evidence.tar.zst" -T "$archive/members"
tar --zstd -xf "$archive/evidence.tar.zst" -C "$archive/verify"
while IFS= read -r file; do cmp "$file" "$archive/verify/$file"; done < "$archive/members"
(cd "$archive/verify/capture" && sha256sum --strict --quiet -c STOCK.sha256 BLIND.sha256 CAPTURE.sha256 INPUT.sha256 REFERENCES.sha256 SEAL-ROOTS.sha256)
(cd "$archive/verify/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$archive/verify/recount" && sha256sum --strict --quiet -c recount.sha256)
(cd "$archive" && sha256sum evidence.tar.zst > SHA256SUMS && wc -c evidence.tar.zst && wc -l members)

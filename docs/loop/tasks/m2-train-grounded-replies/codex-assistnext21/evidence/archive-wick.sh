#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
archive=$(realpath -m "$2")
mkdir "$archive"
cd "$run"
# Retain the exact executables referenced in capture seals, plus writer
# overlays, compiled runner, calibration, all raw/graded data and receipts.
find capture rejected-preflight audit analysis results grade writer fallback-audit -type f \
  ! -path '*/owned-capture-target/release/deps/*' ! -path '*/owned-capture-target/release/build/*' \
  ! -path '*/owned-capture-target/release/incremental/*' \
  ! -path 'fallback-audit/source/*' ! -path 'fallback-audit/target/*' ! -path 'fallback-audit/first-pass-through-period/*' \
  ! -path 'writer/test-target/*' ! -path 'writer/source/*' ! -path 'writer/target/*' > "$archive/members"
find writer/source/docs/labs/question-causal-state/assistant-next -type f >> "$archive/members"
awk '{print "writer/" $2}' writer/source-and-binary.sha256 >> "$archive/members"
awk '{print "fallback-audit/" $2}' fallback-audit/seal >> "$archive/members"
LC_ALL=C sort -u "$archive/members" -o "$archive/members"
tar --zstd -cf "$archive/evidence.tar.zst" --files-from="$archive/members"
check=$(mktemp -d "$run/archive-readback.XXXXXX")
tar --zstd -xf "$archive/evidence.tar.zst" -C "$check"
while IFS= read -r path; do cmp -- "$path" "$check/$path"; done < "$archive/members"
(cd "$check/results" && sha256sum -c raw.sha256)
(cd "$check/fallback-audit" && sha256sum -c seal) > "$check/fallback-checked.txt"
(cd "$check/audit/fresh" && sha256sum -c AUDIT.sha256 && sha256sum -c ENTRY.sha256) > "$check/audit-checked.txt"
(cd "$check/writer" && sha256sum -c source-and-binary.sha256)
(cd "$check/audit/final" && sha256sum -c FIT.sha256) > "$check/fit-checked.txt"
(cd "$check/capture" && sha256sum -c PRESEAL.sha256 && sha256sum -c CAPTURE.sha256) > "$check/capture-checked.txt"
(cd "$archive" && sha256sum evidence.tar.zst > SHA256SUMS)
wc -l < "$archive/members"

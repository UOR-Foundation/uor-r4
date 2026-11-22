#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$run"
(cd audit && sha256sum -c AUDIT.sha256 && sha256sum -c PREDISPATCH.sha256) >/dev/null
audit_files=(audit/AUDIT.sha256)
while IFS= read -r name; do
  path=$(realpath --relative-to="$run" "audit/$name")
  case "$path" in
    audit/*) audit_files+=("$path") ;;
    capture/*|tool/*|fixture/*|results/*|independent/*|grade/*|calibration-grade/*) ;;
    *) echo "Manifest entry outside archived directories: $path" >&2; exit 1 ;;
  esac
done < <(awk '{print $2}' audit/{AUDIT,PREDISPATCH}.sha256 | sort -u)
tar --exclude='capture/owned-capture-target' --exclude='independent/target' --exclude='fixture/*-target' --exclude='fixture/*source' --zstd -cf "$out/evidence.tar.zst" capture tool fixture results independent calibration-grade grade "${audit_files[@]}"
cd "$out"
zstd -tq evidence.tar.zst
sha256sum evidence.tar.zst > SHA256SUMS
tar --zstd -xf evidence.tar.zst --to-command='case "$TAR_FILENAME" in results/nothing-base.json|results/home-base.json|results/nothing-entry.json|results/home-entry.json|results/nothing-eos.json|results/home-eos.json|results/nothing-both.json|results/home-both.json) sha256sum | sed "s|  -$|  $TAR_FILENAME|";; *) cat >/dev/null;; esac' > raw.sha256
test "$(wc -l < raw.sha256)" -eq 8
cd "$run"
sha256sum -c "$out/raw.sha256"

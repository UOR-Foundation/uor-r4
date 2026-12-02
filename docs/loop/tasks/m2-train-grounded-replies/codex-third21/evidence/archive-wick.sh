#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$run"
(cd audit && sha256sum -c AUDIT.sha256 && sha256sum -c PREDISPATCH.sha256) >/dev/null
audit_files=(audit/AUDIT.sha256)
while IFS= read -r name; do
  audit_files+=("audit/$name")
done < <(awk '{print $2}' audit/{AUDIT,PREDISPATCH}.sha256 | sort -u)
tar --exclude='capture/owned-capture-target' --exclude='*/target' --exclude='*-target' --exclude='fixture/*source' --exclude='independent/legacy-smoke' --exclude='audit/*policies.json' --zstd -cf "$out/evidence.tar.zst" capture tool fixture results independent grade "${audit_files[@]}"
cd "$out"
zstd -tq evidence.tar.zst
sha256sum evidence.tar.zst > SHA256SUMS
tar --zstd -xf evidence.tar.zst --to-command='case "$TAR_FILENAME" in results/native.json|results/stored-nothing.json|results/stored-home.json|results/populated-nothing.json|results/populated-home.json) sha256sum | sed "s|  -$|  $TAR_FILENAME|";; *) cat >/dev/null;; esac' > raw.sha256
test "$(wc -l < raw.sha256)" -eq 5
cd "$run"
sha256sum -c "$out/raw.sha256"

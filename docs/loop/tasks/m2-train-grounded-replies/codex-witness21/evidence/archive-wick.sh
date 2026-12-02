#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$run"
tar --exclude='capture/owned-capture-target' --exclude='*/target' --exclude='*-target' --exclude='fixture/*source' --exclude='independent/legacy-smoke' --exclude='audit/*policies.json' --zstd -cf "$out/evidence.tar.zst" capture tool fixture results independent calibration-grade grade boundary audit
cd "$out"
zstd -tq evidence.tar.zst
sha256sum evidence.tar.zst > SHA256SUMS
tar --zstd -xf evidence.tar.zst --to-command='case "$TAR_FILENAME" in results/off.json|results/verified.json|results/absent.json|results/wrong-address.json) sha256sum | sed "s|  -$|  $TAR_FILENAME|";; *) cat >/dev/null;; esac' > raw.sha256
test "$(wc -l < raw.sha256)" -eq 4
cd "$run"
sha256sum -c "$out/raw.sha256"

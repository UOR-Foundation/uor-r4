#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$run"
(cd results && sha256sum -c raw.sha256)
(cd audit/independent.* && sha256sum -c AUDIT.sha256)
(cd trace/interpret && sha256sum -c interpretation.sha256)
tar --exclude='*/owned-capture-target/release/deps' --exclude='*/owned-capture-target/release/build' --exclude='*/owned-capture-target/release/incremental' --zstd -cf "$out/evidence.tar.zst" capture capture-preflight-rejected results analysis audit trace/calibration trace/interpret trace/source/docs/labs/question-causal-state/post-job-lookup trace/target/release/post-job-trace
cd "$out"
zstd -tq evidence.tar.zst
sha256sum evidence.tar.zst > SHA256SUMS
check=$(mktemp -d "$run/archive-readback.XXXXXX")
tar --zstd -xf evidence.tar.zst -C "$check"
(cd "$check/results" && sha256sum -c raw.sha256)
(cd "$check/capture" && sha256sum -c PRESEAL.sha256 && sha256sum -c CAPTURE.sha256) > "$check/capture.checked"
(cd "$check/audit" && sha256sum -c FIT.sha256)
(cd "$check"/audit/independent.* && sha256sum -c AUDIT.sha256)
(cd "$check/trace/interpret" && sha256sum -c interpretation.sha256)

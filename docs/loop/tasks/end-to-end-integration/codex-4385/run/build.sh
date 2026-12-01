#!/usr/bin/env bash
# Build on x86-64 Linux with Rust, CUDA 13.1 and cuobjdump. Opens no CUDA context.
set -euo pipefail
[[ $# == 2 ]] || { echo 'usage: build.sh CARGO_TARGET_DIR FRESH_OUTPUT' >&2; exit 64; }
export CARGO_TARGET_DIR=$(realpath -m "$1")
export UOR_NVCC_ARCH=compute_89 CUDA_DISABLE_PTX_JIT=1
out=$(realpath -m "$2")
repo=$(cd "$(dirname "$0")/../../../../../.." && pwd)
cd "$repo"
u=docs/loop/tasks/end-to-end-integration
mkdir "$out"
for adapter in "$u/codex-4383/read" "$u/codex-4384/reader"; do
    cargo build --release --locked --offline --features cuda --manifest-path "$adapter/Cargo.toml"
    cargo test --release --locked --offline --manifest-path "$adapter/Cargo.toml"
done
install -m 755 "$CARGO_TARGET_DIR/release/v3-occurrence-read" "$CARGO_TARGET_DIR/release/source-rank" "$out/"
"$out/v3-occurrence-read" image > "$out/image.json"
image=$(jq -er '.[2]' "$out/image.json")
# Fingerprinted build directories may coexist in a Cargo cache. Identify the exact embedded image.
while IFS= read -r -d '' file; do
    if [[ $(sha256sum "$file" | cut -d' ' -f1) == "$image" ]]; then cp "$file" "$out/train.cubin"; break; fi
done < <(find "$CARGO_TARGET_DIR/release/build" -name native-vector.cubin -print0)
cuobjdump --dump-sass "$out/train.cubin" > "$out/train.sass"
awk -f "$u/codex-4383/read/audit-sm89.awk" "$out/train.sass" | tee "$out/audit.txt"
(cd "$out" && sha256sum source-rank v3-occurrence-read train.cubin train.sass audit.txt image.json > build.sha256)

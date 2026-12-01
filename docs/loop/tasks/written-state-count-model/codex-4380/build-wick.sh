#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick ]]
unit=$(dirname "$(realpath "$0")")
repo=$(realpath "$unit/../../../../..")
prior="$unit/../codex-4379"
out=$(realpath -m "${1:?new build directory}")
mkdir "$out"; cd "$out"
for spec in "shard:$unit/shard/shard.cu" "merge:$unit/merge/merge.cu" "emit:$prior/gpu/emit.cu" "replay:$prior/gpu/replay.cu"; do
    /usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o "${spec%%:*}" "${spec#*:}"
    name=${spec%%:*}
    bash "$unit/shard/audit-sass.sh" "$name" "$name" > "$name.sass-audit"
done
rustc --edition=2021 -O -D warnings "$repo/crates/uor-r4-discrete/src/bin/exact-suffix-count.rs" -o table
rustc --edition=2021 -O -D warnings "$prior/oracle/main.rs" -o oracle
rustc --edition=2021 -O -D warnings "$unit/reference.rs" -o reference
sha256sum shard merge emit replay table oracle reference *.sass-audit > binaries.sha256
